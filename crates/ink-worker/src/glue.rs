//! The Workers runtime around [`crate::routes`]: the `fetch` event, the D1
//! query and the response. No logic is here that a native test could run.

use std::rc::Rc;

use ink_core::Index;
use js_sys::{JsString, Uint8Array};
use serde::Deserialize;
use wasm_bindgen::prelude::wasm_bindgen;
use worker::d1::serde_wasm_bindgen;
use worker::{
    Context, Env, Request, Response, ScheduleContext, ScheduledEvent, console_error, event,
};

use crate::cache::Cache;
use crate::chunks::{self, ChunkRow, LoadProblem};
use crate::pages::{self, Page, PageRequest};
use crate::routes::{self, Plan, Reply};

#[wasm_bindgen]
extern "C" {
    /// The `TextEncoder` of the runtime.
    type TextEncoder;
    #[wasm_bindgen(constructor)]
    fn new() -> TextEncoder;
    /// UTF-8 bytes of a JavaScript string, encoded natively.
    #[wasm_bindgen(method)]
    fn encode(this: &TextEncoder, text: &JsString) -> Uint8Array;
}

/// One row of [`chunks::SELECT_CURRENT`], with the piece still in
/// JavaScript. `String` would copy it with a JavaScript loop over each
/// character, which is slow in a new isolate; [`TextEncoder`] and one copy
/// into Wasm memory are not.
#[derive(Deserialize)]
struct JsRow {
    version: String,
    seq: u32,
    #[serde(with = "serde_wasm_bindgen::preserve")]
    body: JsString,
    chunks: u32,
    bytes: u64,
}

thread_local! {
    /// The index of this isolate (see [`crate::cache`]).
    static INDEX: Cache<Index> = Cache::default();
}

/// The current stored index: from the cache, or from D1 with the I/O of
/// this request.
pub(crate) async fn load(env: &Env) -> Result<Rc<Index>, LoadProblem> {
    let cache = INDEX.with(Cache::clone);
    let fetch = || async {
        let db = env.d1("DB").map_err(|_| LoadProblem::Storage)?;
        let result = db
            .prepare(chunks::SELECT_CURRENT)
            .all()
            .await
            .map_err(|_| LoadProblem::Storage)?;
        let rows = result
            .results::<JsRow>()
            .map_err(|_| LoadProblem::Storage)?;
        let encoder = TextEncoder::new();
        let rows = rows.into_iter().map(|row| ChunkRow {
            body: encoder.encode(&row.body).to_vec(),
            version: row.version,
            seq: row.seq,
            chunks: row.chunks,
            bytes: row.bytes,
        });
        Ok(rows.collect::<Vec<_>>())
    };
    cache.get_or_load(fetch, |rows| chunks::index(&rows)).await
}

/// The dictionary, then the answer of `route`.
async fn answer(route: &routes::Route, env: &Env) -> Reply {
    let index = load(env).await;
    if let Err(problem) = &index {
        // The log names the step; the client gets the generic body.
        console_error!("dictionary load failed: {problem}");
    }
    routes::answer(route, index.as_deref().ok())
}

/// The reply, whether it is for a HEAD, and its `Retry-After`.
async fn reply(
    req: &Request,
    env: &Env,
    ctx: &Context,
) -> worker::Result<(Reply, bool, Option<u32>)> {
    let url = req.url()?;
    // `Request::method` maps an unknown method to GET; read the real one.
    let method = req.inner().method();
    let request = routes::Request {
        method: &method,
        path: url.path(),
        query: url.query().unwrap_or(""),
    };
    let mut retry_after = None;
    let reply = match routes::plan(&request) {
        Plan::Reply(reply) => reply,
        Plan::Load(route) => answer(&route, env).await,
        Plan::Key(route) => match crate::kit_glue::legacy(req, env, ctx).await? {
            Ok(token) => {
                let reply = answer(&route, env).await;
                crate::kit_glue::used_after(env, ctx, &token, reply.status);
                reply
            }
            Err(refused) => {
                retry_after = refused.retry_after;
                refused.reply
            }
        },
    };
    Ok((reply, method == "HEAD", retry_after))
}

/// A web page (see [`crate::pages`]).
async fn page(page: &Page, req: &Request, env: &Env) -> worker::Result<Response> {
    let url = req.url()?;
    let method = req.inner().method();
    // The configured origin only (ticket 05, decision 1), never the URL.
    let configured =
        crate::account::settings::origin(&|name: &str| crate::account_glue::setting(env, name));
    let origin = configured.clone().unwrap_or_default();
    let request = PageRequest {
        method: &method,
        path: url.path(),
        query: url.query().unwrap_or(""),
        origin: &origin,
    };
    // The site limit first: a refused page loads no dictionary.
    if let Err(seconds) = crate::kit_glue::page_limit(req, env).await? {
        return page_response(pages::too_many(&request, seconds), &method);
    }
    if let Err(problem) = configured {
        console_error!("{}: Missing or Invalid", problem.0);
        return page_response(pages::account::server_error("", request.path), &method);
    }
    let index = if page.needs_index() {
        let index = load(env).await;
        if let Err(problem) = &index {
            console_error!("dictionary load failed: {problem}");
        }
        index.ok()
    } else {
        None
    };
    page_response(pages::render(page, &request, index.as_ref()), &method)
}

/// A page answer as a response; a HEAD gets no body.
fn page_response(reply: pages::PageReply, method: &str) -> worker::Result<Response> {
    let body = if method == "HEAD" {
        String::new()
    } else {
        reply.body
    };
    let mut response = Response::ok(body)?.with_status(reply.status);
    for (name, value) in reply.headers {
        response.headers_mut().set(name, value)?;
    }
    Ok(response)
}

/// Every request: its answer, with the header of [`crate::robots`] when
/// the variable of the preview says so.
#[event(fetch)]
async fn fetch(req: Request, env: Env, ctx: Context) -> worker::Result<Response> {
    let mut response = respond(req, &env, &ctx).await?;
    let setting = env.var(crate::robots::VAR).ok().map(|v| v.to_string());
    if let Some((name, value)) = crate::robots::header(setting.as_deref()) {
        response.headers_mut().set(name, value)?;
    }
    Ok(response)
}

/// The answer of a request.
async fn respond(req: Request, env: &Env, ctx: &Context) -> worker::Result<Response> {
    // The agent surface first: its paths are outside `/api/` too
    // (`/mcp`, `/a2a`, `/llms.txt`, …), and every method of them is its own.
    if crate::surface::is_surface(req.path().as_str()) {
        return crate::kit_glue::surface(req, env, ctx).await;
    }
    // Sign-in, keys and contact: one handler, one set of answer rules.
    let account = crate::account::route(&req.inner().method(), req.path().as_str());
    if let Some(route) = account {
        return crate::account_glue::handle(route, req, env).await;
    }
    let found = req
        .url()
        .ok()
        .and_then(|url| pages::route(&req.inner().method(), url.path(), url.query().unwrap_or("")));
    if let Some(found) = found {
        return page(&found, &req, env).await;
    }
    let (reply, head, retry_after) = match reply(&req, env, ctx).await {
        Ok(found) => found,
        Err(_) => {
            console_error!("request failed in the runtime");
            (Reply::error(500, "Internal error"), false, None)
        }
    };
    let mut response = if head {
        Response::empty()?
    } else {
        Response::ok(reply.body)?
    }
    .with_status(reply.status);
    response
        .headers_mut()
        .set("content-type", "application/json")?;
    if let Some(seconds) = retry_after {
        response
            .headers_mut()
            .set("retry-after", &seconds.to_string())?;
    }
    Ok(response)
}

/// Housekeeping from the cron trigger: one D1 batch deletes sign-in
/// challenges, sends and sessions that ended (`passwordless_auth::sql::prune`).
#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    crate::account_glue::prune(&env).await;
}
