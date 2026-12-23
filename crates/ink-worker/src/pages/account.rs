//! The pages of sign-in (`crate::account`), in the frame of the site
//! (the key page: `keys_view.rs`; the message pages: `message_view.rs`).
//! Every answer of an account path gets `no-store` and
//! `Referrer-Policy: strict-origin` ([`finish`]): a `Referer` is only the
//! origin, so the address of the confirm page, which holds the link
//! token, never leaves the page, not even to this site (script, styles,
//! the next page). The sign-in pages are not indexed. The `passwordless-auth` README asks for `no-referrer`, but with
//! it Chromium sends `Origin: null` on the form `POST` (Fetch standard,
//! "append a request `Origin` header"), and `request_is_same_origin` then
//! refuses every confirm and code `POST`. With `strict-origin` the
//! `Origin` stays (tests/browser/account.test.mjs proves both).

use askama::Template;

use super::PageReply;
use super::assets;
use super::facts::{ANONYMOUS, WITH_KEY};
use super::headers::{Cache, Kind, headers};
use super::layout::Layout;
use super::render::error_page;
use super::templates::KeyPage;

pub use super::notice_view::{Notice, notice};

/// The one neutral refusal of the code and link steps: it never says why
/// and never shows the attempts left (`passwordless-auth` README).
pub const REFUSED: &str = "This code or link does not work. Check it, or ask for a new one.";

/// The neutral answer to every sign-in request.
pub const SENT: &str = "If the address can receive email, a sign-in email is on its way. \
Enter the code from it below, or open its link.";

/// The referrer policy of every answer of an account path: a `Referer`
/// is only the origin, so an address with a link token or an email
/// address in its query never leaves the page, and a form `POST` keeps
/// its `Origin` (see the module documentation).
pub const REFERRER_POLICY: &str = "strict-origin";

/// Renders `template` with `status` and the headers of an account page;
/// the sign-in pages are not indexed.
pub(super) fn answer(
    template: &impl Template,
    status: u16,
    sign_in: bool,
    origin: &str,
) -> PageReply {
    let Ok(body) = template.render() else {
        return error_page(500, origin, "/");
    };
    PageReply {
        status,
        headers: headers(Kind::Html, Cache::NoStore, !sign_in),
        body,
    }
}

/// The rules of every answer of an account path, also of the 405, 413,
/// 429 and 500 pages: [`REFERRER_POLICY`] and `no-store`. The Worker
/// applies it in one place, where an account answer becomes a response.
pub fn finish(mut reply: PageReply) -> PageReply {
    reply
        .headers
        .retain(|(name, _)| *name != "referrer-policy" && *name != "cache-control");
    reply.headers.push(("referrer-policy", REFERRER_POLICY));
    reply.headers.push(("cache-control", "no-store"));
    reply
}

/// `/get-api-key` signed out, and `/sign-in` with an error: the email form.
pub fn sign_in_form(
    origin: &str,
    status: u16,
    error: Option<&'static str>,
    email: &str,
    next: &'static str,
) -> PageReply {
    let page = KeyPage {
        layout: Layout::new(
            "Get an API Key — Inkoranyamuga",
            "Sign in with your email address to get a free key for the Inkoranyamuga API.",
            origin,
            "/get-api-key",
        ),
        anonymous: ANONYMOUS,
        with_key: WITH_KEY,
        error,
        email: email.to_owned(),
        next,
    };
    answer(&page, status, false, origin)
}

/// `/sign-in/code`.
#[derive(Template)]
#[template(path = "account/code.html")]
struct CodePage {
    layout: Layout,
    message: &'static str,
    refused: bool,
    unsure: bool,
    next: &'static str,
}

/// The text of the code form when the send outcome is unknown.
pub const UNSURE: &str = "The email service did not confirm the send, so the email may not arrive. \
If it arrives, enter its code below. If not, ask for a new email in a minute.";

/// Why the code form shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeState {
    /// After the email ([`SENT`], 200).
    Sent,
    /// The send outcome is unknown ([`UNSURE`], 202): the email may arrive.
    Unsure,
    /// After a refused code ([`REFUSED`], 400).
    Refused,
}

/// The code form.
pub fn code_page(origin: &str, state: CodeState, next: &'static str) -> PageReply {
    let (status, message) = match state {
        CodeState::Sent => (200, SENT),
        CodeState::Unsure => (202, UNSURE),
        CodeState::Refused => (400, REFUSED),
    };
    let page = CodePage {
        layout: Layout::new(
            "Check your email — Inkoranyamuga",
            SENT,
            origin,
            "/sign-in/code",
        ),
        message,
        refused: state == CodeState::Refused,
        unsure: state == CodeState::Unsure,
        next,
    };
    answer(&page, status, true, origin)
}

/// `/sign-in/link`: the confirm page.
#[derive(Template)]
#[template(path = "account/confirm.html")]
struct ConfirmPage<'a> {
    layout: Layout,
    principal: &'a str,
    id: &'a str,
    token: &'a str,
    nonce: &'a str,
    script: String,
}

/// The hidden fields of one confirm page.
pub struct Confirm<'a> {
    /// The address of the challenge.
    pub principal: &'a str,
    /// The challenge id.
    pub id: &'a str,
    /// The link token: a bearer credential, never logged.
    pub token: &'a str,
    /// The one-time nonce of this browser.
    pub nonce: &'a str,
}

/// The confirm page: the address in large type and a button that names
/// it. `confirm.js` disables the button at once and enables it after a
/// user action or 500 ms of focus; without JavaScript it works at once.
pub fn confirm_page(origin: &str, confirm: &Confirm<'_>) -> PageReply {
    let page = ConfirmPage {
        layout: Layout::new(
            "Confirm sign-in — Inkoranyamuga",
            "Confirm your sign-in.",
            origin,
            "/sign-in/link",
        ),
        principal: confirm.principal,
        id: confirm.id,
        token: confirm.token,
        nonce: confirm.nonce,
        script: assets::JS_CONFIRM.href(),
    };
    answer(&page, 200, true, origin)
}

/// An empty `303 See Other` with the headers of an account page; the glue
/// adds `Location`.
pub fn see_other() -> PageReply {
    PageReply {
        status: 303,
        headers: headers(Kind::Html, Cache::NoStore, false),
        body: String::new(),
    }
}

/// The 500 page of a setting that is missing or not valid (the log names
/// it), and of a storage error.
pub fn server_error(origin: &str, path: &str) -> PageReply {
    error_page(500, origin, path)
}

/// The 404 page of today, for a correction page of an id that the
/// dictionary does not have.
pub fn not_found(origin: &str, path: &str) -> PageReply {
    error_page(404, origin, path)
}

/// The 405 page of an account path, with its own `Allow`.
pub fn method_not_allowed(origin: &str, path: &str, allow: &'static str) -> PageReply {
    let mut out = error_page(405, origin, path);
    for header in &mut out.headers {
        if header.0 == "allow" {
            header.1 = allow;
        }
    }
    out
}
