//! The account pages with one message and one link: refusals, a link
//! that no longer opens, signed out, and the limits of sign-in.

use askama::Template;

use super::PageReply;
use super::account::{REFUSED, answer};
use super::layout::Layout;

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
    /// Every session of the account ended (200).
    SignedOutEverywhere,
    /// A wrong or missing CSRF value (403).
    BadCsrf,
    /// Too many sign-in requests from one client (429, `Retry-After`).
    TooMany,
    /// Too many messages from one client or its network in a minute (429,
    /// `Retry-After`), before the body is read: nothing was sent.
    MessagesTooMany,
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
        Notice::SignedOutEverywhere => (
            200,
            "Signed out everywhere",
            "All your browsers are signed out. Your API keys keep working.",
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
            "Too many sign-in requests from your network. Wait a minute, then try again.",
            true,
            ("/", "Back to Dictionary"),
        ),
        Notice::MessagesTooMany => (
            429,
            "Message not sent",
            "Your message is not sent: too many messages came from your connection in the last \
minute. Go back, wait one minute, then send it again.",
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
    let mut out = answer(&page, status, true, origin);
    if matches!(which, Notice::TooMany | Notice::MessagesTooMany) {
        out.headers.push(("retry-after", "60"));
    }
    out
}
