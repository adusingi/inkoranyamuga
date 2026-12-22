//! The Workers runtime around [`crate::caller`] and [`crate::surface`]:
//! the rate-limit bindings, the key lookup in D1, and the request and
//! response of the agent surface. Logs name a step or a level, never a
//! key, an address or a query.

use api_tokens::sql::{ActiveToken, FoundRow, Statement, Value};
use js_sys::Uint8Array;
use rate_limit::{Count, Counter, Key, Level};
use serde::Deserialize;
use wasm_bindgen::JsValue;
use worker::{Context, Env, Request, Response, console_error};

use crate::caller::{self, Refused, StoreError};
use crate::surface::{self, ORIGIN_VAR};

/// Counts each level with the rate-limit binding of the same name (the
/// adapter of the `rate-limit` README, step 3).
pub(crate) struct Bindings<'a>(&'a Env);

/// The counter of the rate-limit bindings.
pub(crate) fn counter(env: &Env) -> Bindings<'_> {
    Bindings(env)
}

impl Counter for Bindings<'_> {
    async fn count(&self, level: &Level, key: Key<'_>) -> Count {
        let Ok(binding) = self.0.rate_limiter(level.name()) else {
            console_error!("rate limit: no binding {}", level.name());
            return Count::Failed;
        };
        match binding.limit(key.as_str().to_owned()).await {
            Ok(outcome) if outcome.success => Count::Within,
            Ok(_) => Count::Over,
            Err(_) => {
                console_error!("rate limit: {} failed", level.name());
                Count::Failed
            }
        }
    }
}

/// The row of `FIND_ACTIVE_TOKEN` as D1 gives it: the BLOB as an array of
/// numbers.
#[derive(Deserialize)]
struct Row {
    id: i64,
    principal: String,
    digest: Vec<u8>,
    last_used_at: Option<i64>,
}

/// The key store in the D1 binding `DB`; "last used" is written after
/// the reply, with `wait_until` of the request.
struct D1Keys<'a>(&'a Env, &'a Context);

/// A parameter as D1 binds it: a number, a string, or a `Uint8Array`.
fn js_value(value: &Value<'_>) -> JsValue {
    match *value {
        // Ids and Unix seconds are below 2^53, so the f64 is exact.
        #[allow(clippy::cast_precision_loss, reason = "below 2^53")]
        Value::Integer(n) => JsValue::from_f64(n as f64),
        Value::Text(text) => JsValue::from_str(text),
        Value::Blob(bytes) => Uint8Array::from(bytes).into(),
    }
}

impl caller::Store for D1Keys<'_> {
    fn used(&self, token: &ActiveToken) {
        let Some(statement) = caller::touch(token, crate::account_glue::now()) else {
            return;
        };
        let env = self.0.clone();
        self.1.wait_until(async move {
            let params: Vec<JsValue> = statement.params().iter().map(js_value).collect();
            let done = match env.d1("DB") {
                Ok(db) => match db.prepare(statement.sql()).bind(&params) {
                    Ok(prepared) => prepared.run().await.is_ok(),
                    Err(_) => false,
                },
                Err(_) => false,
            };
            // A failure never fails the request, and the log holds no data.
            if !done {
                console_error!("key touch failed");
            }
        });
    }

    async fn first_row(&self, statement: &Statement<'_>) -> Result<Option<FoundRow>, StoreError> {
        let failed = |_| {
            console_error!("key lookup failed");
            StoreError::Database
        };
        let db = self.0.d1("DB").map_err(failed)?;
        let params: Vec<JsValue> = statement.params().iter().map(js_value).collect();
        let row: Option<Row> = db
            .prepare(statement.sql())
            .bind(&params)
            .map_err(failed)?
            .first(None)
            .await
            .map_err(failed)?;
        Ok(row.map(|r| FoundRow {
            id: r.id,
            principal: r.principal,
            digest: r.digest,
            last_used_at: r.last_used_at,
        }))
    }
}

/// `CF-Connecting-IP`: set by the Cloudflare edge, never by the client.
fn address(req: &Request) -> worker::Result<Option<String>> {
    req.headers().get("cf-connecting-ip")
}

/// The site limit of a web page: `Err` holds the seconds of
/// `Retry-After`.
pub(crate) async fn page_limit(req: &Request, env: &Env) -> worker::Result<Result<(), u32>> {
    Ok(caller::page(&Bindings(env), address(req)?.as_deref()).await)
}

/// Marks `token` as used after a 2xx answer of a legacy route.
pub(crate) fn used_after(env: &Env, ctx: &Context, token: &ActiveToken, status: u16) {
    caller::used_after(&D1Keys(env, ctx), token, status);
}

/// The key gate of a legacy route.
pub(crate) async fn legacy(
    req: &Request,
    env: &Env,
    ctx: &Context,
) -> worker::Result<Result<ActiveToken, Refused>> {
    let headers = req.headers();
    let (authorization, x_api_key) = (headers.get("authorization")?, headers.get("x-api-key")?);
    Ok(caller::legacy(
        &Bindings(env),
        &D1Keys(env, ctx),
        address(req)?.as_deref(),
        authorization.as_deref(),
        x_api_key.as_deref(),
    )
    .await)
}

/// The answer of a request to the agent surface.
pub(crate) async fn surface(
    mut req: Request,
    env: &Env,
    ctx: &Context,
) -> worker::Result<Response> {
    let configured = env.var(ORIGIN_VAR).ok().map(|v| v.to_string());
    if let Err(problem) = surface::origin(configured.as_deref()) {
        console_error!("{ORIGIN_VAR}: {problem:?}");
    }
    let url = req.url()?;
    let content_length = req.headers().get("content-length")?;
    if surface::too_large(content_length.as_deref()) {
        let message = "The body is larger than 64 KiB";
        return to_worker(surface::error(413, "payload_too_large", message));
    }
    let request = agent_surface::Request {
        // `Request::method` maps an unknown method to GET; read the real one.
        method: req.inner().method(),
        origin: String::new(),
        path: url.path().to_owned(),
        query: url.query().unwrap_or("").to_owned(),
        headers: req.headers().entries().collect(),
        body: req.bytes().await?,
    };
    let address = address(&req)?;
    let answer = surface::serve(
        request,
        configured.as_deref(),
        address.as_deref(),
        &Bindings(env),
        &D1Keys(env, ctx),
        async || {
            let index = crate::glue::load(env).await;
            if let Err(problem) = &index {
                console_error!("dictionary load failed: {problem}");
            }
            index.ok()
        },
    )
    .await;
    to_worker(answer)
}

/// A response of the crate as a `worker::Response`.
fn to_worker(answer: agent_surface::Response) -> worker::Result<Response> {
    let mut response = Response::from_bytes(answer.body)?.with_status(answer.status);
    let headers = response.headers_mut();
    // `set` replaces the `application/octet-stream` of `from_bytes`; a
    // name that the answer repeats is appended.
    for (i, (name, value)) in answer.headers.iter().enumerate() {
        let repeated = answer.headers[..i].iter().any(|(n, _)| n == name);
        if repeated {
            headers.append(name, value)?;
        } else {
            headers.set(name, value)?;
        }
    }
    Ok(response)
}
