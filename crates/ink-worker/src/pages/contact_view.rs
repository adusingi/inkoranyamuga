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
    /// The provider refused the message (503); the typed values stay.
    Failed,
    /// The send outcome is unknown (202): the message was maybe sent, so a
    /// second send can make a copy. The typed values stay.
    MaybeSent,
    /// The sixth message in a minute (429); the typed values stay.
    TooMany,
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
