//! The page of `/contact`: the form, its errors with the typed values,
//! and the success text of today.

use super::PageReply;
use super::account::answer;
use super::layout::Layout;
use super::templates::ContactPage;
use crate::account::contact::{ContactForm, Invalid};

/// The default message of the rotation form, as today.
pub const ROTATION_MESSAGE: &str = "I need to rotate my API key for this account. Please revoke the current key and send instructions for issuing a new one.";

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
    /// The send failed (503); the typed values stay.
    Failed,
    /// The sixth message in a minute (429); the typed values stay.
    TooMany,
}

/// `/contact` with `form` and its outcome; `count` is the number of terms.
pub fn contact_page(
    origin: &str,
    count: String,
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
        ContactOutcome::TooMany => (
            429,
            Some("Too many messages. Wait a minute, then send it again."),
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
    if outcome == ContactOutcome::TooMany {
        out.headers.push(("retry-after", "60"));
    }
    out
}
