//! The page of `/contact`: the form, its errors with the typed values,
//! and the success text of today.

use super::PageReply;
use super::account::answer;
use super::layout::Layout;
use super::templates::ContactPage;
use crate::account::contact::{ContactForm, Invalid};

/// The default message of the rotation form, as today.
pub const ROTATION_MESSAGE: &str = "I need to rotate my API key for this account. Please revoke the current key and send instructions for issuing a new one.";

/// The form of `GET /contact?…`: `mode=api-key-rotation` (with the
/// default message of today) and a first `email`.
pub fn form_from_query(query: &str) -> ContactForm {
    let mut form = ContactForm::default();
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        match &*name {
            "mode" => form.rotation = value == "api-key-rotation",
            "email" if form.email.is_empty() => form.email = value.into_owned(),
            _ => {}
        }
    }
    if form.rotation {
        ROTATION_MESSAGE.clone_into(&mut form.message);
    }
    form
}

/// What the contact page shows after a `POST`, or on a `GET`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactOutcome {
    /// The empty form (`GET`).
    Form,
    /// The message was sent (200).
    Sent,
    /// A check failed (400); the typed values stay.
    Invalid(Invalid),
    /// No provider or no inbox (503); the typed values stay.
    NotConfigured,
    /// The provider refused the message (503); the typed values stay.
    Failed,
    /// The send outcome is unknown (202): the message was maybe sent, so a
    /// second send can make a copy. The typed values stay.
    MaybeSent,
    /// The sixth message in a minute (429); the typed values stay.
    TooMany,
    /// A daily limit is reached (429, `account::contact_limit`); nothing
    /// was sent and the typed values stay.
    DailyLimit,
    /// The daily limit could not count (503): nothing was sent, and the
    /// typed values stay.
    Unavailable,
}

/// `/contact` with `form` and its outcome; `count` is the number of terms,
/// `None` when the dictionary did not load (the page then names none).
pub fn contact_page(
    origin: &str,
    count: Option<String>,
    form: ContactForm,
    outcome: ContactOutcome,
) -> PageReply {
    let (status, problem, invalid) = match outcome {
        ContactOutcome::Form => (200, None, ""),
        ContactOutcome::Sent => (200, None, ""),
        ContactOutcome::Invalid(why) => (400, Some(why.text()), why.field()),
        ContactOutcome::NotConfigured => {
            (503, Some("Email service not configured."), "contact-submit")
        }
        ContactOutcome::Failed => (503, Some("Failed to send message."), "contact-submit"),
        ContactOutcome::MaybeSent => (
            202,
            Some(
                "The email service did not confirm the send, so your message was maybe sent. \
If you send it again, the team may get two copies.",
            ),
            "contact-submit",
        ),
        ContactOutcome::TooMany => (
            429,
            Some("Too many messages. Wait a minute, then send it again."),
            "contact-submit",
        ),
        ContactOutcome::DailyLimit => (
            429,
            Some(
                "Too many messages in the last 24 hours, from your network or to this site. \
Your message was not sent. Try again tomorrow.",
            ),
            "contact-submit",
        ),
        ContactOutcome::Unavailable => (
            503,
            Some("Email is unavailable. Your message was not sent. Try again in a few minutes."),
            "contact-submit",
        ),
    };
    let page = ContactPage {
        layout: Layout::new(
            "Contact — Inkoranyamuga",
            "Submit a correction or new term suggestion for the Inkoranyamuga Kinyarwanda IT dictionary.",
            origin,
            "/contact",
        ),
        count,
        rotation: form.rotation,
        sent: outcome == ContactOutcome::Sent,
        problem,
        invalid,
        form,
    };
    let mut out = answer(&page, status, false, origin);
    match outcome {
        ContactOutcome::TooMany => out.headers.push(("retry-after", "60")),
        // The window slides, so after one day no counted message is in it.
        ContactOutcome::DailyLimit => out.headers.push(("retry-after", "86400")),
        _ => {}
    }
    out
}
