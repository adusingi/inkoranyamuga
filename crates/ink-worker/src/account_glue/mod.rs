//! The Workers runtime around [`crate::account`]: the order of the checks,
//! the request parts that the handlers read, and the response. Logs name
//! a setting or a step, never a query string, a form body, a cookie, an
//! address, a code, a token or a key.
//!
//! Order of every request of these paths: the site limit, the configured
//! origin, then for a `POST` the same-origin check and the body limit
//! before the body is read; the handler checks the CSRF state where
//! there is a session.

mod d1;
mod keys;
mod mail;
mod message;
mod redeem_steps;
mod session;
mod sign_in;

use worker::{Env, Request, Response, console_error};

use crate::account::form::{self, MAX_FORM_BYTES, PostHeaders, Refusal};
use crate::account::{Route, is_message, is_post, settings};
use crate::pages::account::{Notice, finish, method_not_allowed, notice, see_other, server_error};
use crate::pages::{self, PageReply, PageRequest};

/// What a handler reads of one request.
pub(crate) struct Call<'a> {
    /// The bindings and settings.
    pub env: &'a Env,
    /// The configured origin (`PUBLIC_ORIGIN`).
    pub origin: String,
    /// The method as the client sent it.
    pub method: String,
    /// The raw query string (it can hold a link token: never log it).
    pub query: String,
    /// The raw `Cookie` header.
    pub cookie: Option<String>,
    /// `CF-Connecting-IP`.
    pub address: Option<String>,
    /// The form body of a `POST` (never log it).
    pub body: String,
}

impl Call<'_> {
    /// A secret or a variable.
    pub fn setting(&self, name: &str) -> Option<String> {
        setting(self.env, name)
    }

    /// The D1 binding.
    pub fn db(&self) -> worker::Result<worker::D1Database> {
        self.env.d1("DB")
    }
}

/// What a handler answers: a page, and maybe cookies and a `Location`.
pub(crate) struct Answer {
    pub page: PageReply,
    pub cookies: Vec<String>,
    pub location: Option<String>,
}

impl From<PageReply> for Answer {
    fn from(page: PageReply) -> Self {
        Self {
            page,
            cookies: Vec::new(),
            location: None,
        }
    }
}

impl Answer {
    /// `303 See Other` to a path of this site.
    pub fn redirect(location: &str, cookies: Vec<String>) -> Self {
        Self {
            page: see_other(),
            cookies,
            location: Some(location.to_owned()),
        }
    }
}

/// A secret, else a variable of the same name.
pub(crate) fn setting(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .map(|value| value.to_string())
        .or_else(|_| env.var(name).map(|value| value.to_string()))
        .ok()
}

/// Unix seconds from the Worker clock (`Date.now()` is milliseconds).
#[allow(clippy::cast_possible_truncation, reason = "seconds fit in i64")]
pub(crate) fn now() -> i64 {
    (js_sys::Date::now() / 1000.0).floor() as i64
}

/// 32 bytes from `crypto.getRandomValues`.
pub(crate) fn random() -> worker::Result<[u8; 32]> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| worker::Error::from("random source failed"))?;
    Ok(bytes)
}

/// The answer of an account route, the message pages too.
pub(crate) async fn handle(route: Route, mut req: Request, env: &Env) -> worker::Result<Response> {
    let url = req.url()?;
    let method = req.inner().method();
    let head = method == "HEAD";
    let path = url.path().to_owned();
    let var = |name: &str| setting(env, name);
    let origin = if is_message(route) {
        settings::origin(&var)
    } else {
        settings::sign_in_origin(&var)
    };
    // The site limit first: a refused request does no work.
    if let Err(seconds) = crate::kit_glue::page_limit(&req, env).await? {
        let shown = origin.as_deref().unwrap_or("");
        let request = PageRequest {
            method: &method,
            path: &path,
            query: "",
            origin: shown,
        };
        return respond(pages::too_many(&request, seconds).into(), head);
    }
    let origin = match origin {
        Ok(origin) => origin,
        Err(problem) => {
            console_error!("{}: missing or not valid for this route", problem.0);
            return respond(server_error("", &path).into(), head);
        }
    };
    if let Route::MethodNotAllowed(allow) = route {
        return respond(method_not_allowed(&origin, &path, allow).into(), head);
    }
    // The message pages check their `POST` with `forms`, in its order.
    if is_message(route) {
        return match message::answer(route, &mut req, env, origin.clone()).await {
            Ok(answer) => respond(answer, head),
            Err(_) => {
                console_error!("message route failed (storage or runtime)");
                respond(server_error(&origin, &path).into(), head)
            }
        };
    }
    let mut body = String::new();
    if is_post(route) {
        let limit = MAX_FORM_BYTES;
        let headers = req.headers();
        let (site, from, length) = (
            headers.get("sec-fetch-site")?,
            headers.get("origin")?,
            headers.get("content-length")?,
        );
        let posted = PostHeaders {
            sec_fetch_site: site.as_deref(),
            origin: from.as_deref(),
            content_length: length.as_deref(),
        };
        match form::check_post(&posted, &origin, limit) {
            Ok(()) => {}
            Err(Refusal::CrossSite) => {
                return respond(notice(&origin, Notice::CrossSite).into(), head);
            }
            Err(Refusal::TooLarge) => {
                return respond(notice(&origin, Notice::TooLarge).into(), head);
            }
        }
        body = req.text().await?;
        if body.len() > limit {
            return respond(notice(&origin, Notice::TooLarge).into(), head);
        }
    }
    let call = Call {
        env,
        origin,
        query: url.query().unwrap_or("").to_owned(),
        cookie: req.headers().get("cookie")?,
        address: req.headers().get("cf-connecting-ip")?,
        method,
        body,
    };
    let answer = match route {
        Route::SignInForm => Ok(sign_in::form(&call)),
        Route::SignIn => sign_in::issue(&call).await,
        Route::CodeForm => Ok(sign_in::code_form(&call)),
        Route::Code => redeem_steps::code(&call).await,
        Route::LinkPage => redeem_steps::link_page(&call).await,
        Route::Link => redeem_steps::link(&call).await,
        Route::SignOut => session::sign_out(&call).await,
        Route::Keys => keys::get(&call).await,
        Route::KeysPost => keys::post(&call).await,
        Route::Contact
        | Route::ContactForm
        | Route::Suggest
        | Route::SuggestForm
        | Route::MethodNotAllowed(_) => Ok(server_error(&call.origin, &path).into()),
    };
    match answer {
        Ok(answer) => respond(answer, head),
        Err(_) => {
            console_error!("account route failed (storage or runtime)");
            respond(server_error(&call.origin, &path).into(), head)
        }
    }
}

/// An answer as a response; a HEAD gets no body. Every answer of an
/// account path passes here, so [`finish`] applies to all of them (the
/// 405, 413, 429 and 500 pages too).
fn respond(answer: Answer, head: bool) -> worker::Result<Response> {
    let page = finish(answer.page);
    let body = if head { String::new() } else { page.body };
    let mut response = Response::ok(body)?.with_status(page.status);
    let headers = response.headers_mut();
    for (name, value) in page.headers {
        headers.set(name, value)?;
    }
    for cookie in &answer.cookies {
        headers.append("set-cookie", cookie)?;
    }
    if let Some(location) = &answer.location {
        headers.set("location", location)?;
    }
    Ok(response)
}

/// Housekeeping: deletes what ended (`passwordless_auth::sql::prune`), as
/// one batch; the sends of the message form that no longer count
/// (`forms::sql::prune`, 7 days); and the rows of the old contact limit
/// (`account::contact_sends`, until a later migration removes that table).
/// The log names the step only.
pub(crate) async fn prune(env: &Env) {
    let Ok(db) = env.d1("DB") else {
        console_error!("prune: no D1 binding");
        return;
    };
    let now = now();
    match passwordless_auth::sql::prune(now) {
        Ok(statements) => {
            if d1::batch(&db, &statements).await.is_err() {
                console_error!("prune: batch failed");
            }
        }
        Err(_) => console_error!("prune: the clock is not Unix seconds"),
    }
    match forms::sql::prune(now) {
        Ok(statement) => {
            if d1::run(&db, &statement).await.is_err() {
                console_error!("prune: form sends failed");
            }
        }
        Err(_) => console_error!("prune: the clock is not Unix seconds"),
    }
    let Some((sql, before)) = crate::account::contact_sends::prune(now) else {
        return;
    };
    let statement = d1::Plain {
        sql,
        params: vec![before],
    };
    if d1::run(&db, &statement).await.is_err() {
        console_error!("prune: contact sends failed");
    }
}
