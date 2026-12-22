//! The pages of sign-in (`crate::account`), in the frame of the site
//! (the key page: `keys_view.rs`; the contact page: `contact_view.rs`).
//! Every answer is `no-store`. The sign-in pages are not indexed and send
//! `Referrer-Policy: strict-origin`: a `Referer` is only the origin, so
//! the address of the confirm page, which holds the link token, never
//! leaves the page, not even to this site (script, styles, the next
//! page). The `passwordless-auth` README asks for `no-referrer`, but with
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

/// The one neutral refusal of the code and link steps: it never says why
/// and never shows the attempts left (`passwordless-auth` README).
pub const REFUSED: &str = "This code or link does not work. Check it, or ask for a new one.";

/// The neutral answer to every sign-in request.
pub const SENT: &str = "If the address can receive email, a sign-in email is on its way. \
Enter the code from it below, or open its link.";

/// Renders `template` with `status` and the headers of an account page.
pub(super) fn answer(
    template: &impl Template,
    status: u16,
    sign_in: bool,
    origin: &str,
) -> PageReply {
    let Ok(body) = template.render() else {
        return error_page(500, origin, "/");
    };
    let mut out = PageReply {
        status,
        headers: headers(Kind::Html, Cache::NoStore, !sign_in),
        body,
    };
    if sign_in {
        for header in &mut out.headers {
            if header.0 == "referrer-policy" {
                header.1 = "strict-origin";
            }
        }
    }
    out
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
    next: &'static str,
}

/// The code form: after the email ([`SENT`], 200) or after a refusal
/// ([`REFUSED`], 400).
pub fn code_page(origin: &str, refused: bool, next: &'static str) -> PageReply {
    let page = CodePage {
        layout: Layout::new(
            "Check your email — Inkoranyamuga",
            SENT,
            origin,
            "/sign-in/code",
        ),
        message: if refused { REFUSED } else { SENT },
        refused,
        next,
    };
    answer(&page, if refused { 400 } else { 200 }, true, origin)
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

/// A page with one message and one link.
#[derive(Template)]
#[template(path = "account/notice.html")]
struct NoticePage {
    layout: Layout,
    heading: &'static str,
    text: &'static str,
    bad: bool,
    link: (&'static str, &'static str),
}

/// The messages of [`notice`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// A link that does not open (200, for every cause).
    LinkGone,
    /// A refused confirm `POST` (400).
    Refused,
    /// A `POST` from another site (403).
    CrossSite,
    /// A body that is not a form (400).
    BadForm,
    /// No `Content-Length`, or a body above the limit (413).
    TooLarge,
    /// No mail provider, or the email failed (503).
    MailUnavailable,
    /// Signed out (200).
    SignedOut,
    /// A wrong or missing CSRF value (403).
    BadCsrf,
    /// Too many messages from one client (429).
    TooMany,
}

/// A notice page.
pub fn notice(origin: &str, which: Notice) -> PageReply {
    let new_email = ("/get-api-key", "Ask for a new email");
    let (status, heading, text, bad, link) = match which {
        Notice::LinkGone => (
            200,
            "Link not valid",
            "This link no longer works. Ask for a new one.",
            true,
            new_email,
        ),
        Notice::Refused => (400, "Sign-in refused", REFUSED, true, new_email),
        Notice::CrossSite => (
            403,
            "Refused",
            "This form must come from this site.",
            true,
            ("/", "Back to Dictionary"),
        ),
        Notice::BadForm => (
            400,
            "Bad request",
            "The form is not valid.",
            true,
            ("/", "Back to Dictionary"),
        ),
        Notice::TooLarge => (
            413,
            "Too large",
            "The form is too large.",
            true,
            ("/", "Back to Dictionary"),
        ),
        Notice::MailUnavailable => (
            503,
            "Email unavailable",
            "The email could not be sent. Try again in a few minutes.",
            true,
            ("/", "Back to Dictionary"),
        ),
        Notice::SignedOut => (
            200,
            "Signed out",
            "You are signed out.",
            false,
            ("/get-api-key", "Sign in again"),
        ),
        Notice::BadCsrf => (
            403,
            "Refused",
            "This request is not valid. Load the page again, then try again.",
            true,
            ("/get-api-key", "Your API keys"),
        ),
        Notice::TooMany => (
            429,
            "Too many requests",
            "Too many requests. Wait a moment, then try again.",
            true,
            ("/", "Back to Dictionary"),
        ),
    };
    let page = NoticePage {
        layout: Layout::new(
            format!("{heading} — Inkoranyamuga"),
            text,
            origin,
            "/get-api-key",
        ),
        heading,
        text,
        bad,
        link,
    };
    answer(&page, status, true, origin)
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
