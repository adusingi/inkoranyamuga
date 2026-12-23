//! What the message pages say after a `GET` or a `POST`: the status, the
//! text above the form, and where the focus goes. Each text says whether
//! the message was sent: "sent" only after the provider took it.

use crate::account::message::FieldProblem;

/// What a message page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The empty form (`GET`, 200).
    Form,
    /// The form cannot be sent now: no key for the stamp (503).
    Unready,
    /// The provider took the message (200): "Thank you".
    Sent,
    /// A field has a problem (422).
    Invalid(FieldProblem),
    /// Sent less than 3 seconds after the page (422).
    TooFast,
    /// Sent more than 24 hours after the page (422).
    TooOld,
    /// The trap field had a value, or the stamp was not valid (400).
    NotSentYet,
    /// The `POST` came from another site (403), was too large (413) or
    /// had a field twice (400): the form again, empty.
    Refused(u16),
    /// This stamp was already sent (409).
    AlreadySent,
    /// A daily limit is reached (429).
    DailyLimit,
    /// The storage, the settings or the provider failed (503).
    Unavailable,
    /// The send outcome is unknown (202): maybe sent.
    MaybeSent,
}

/// Sent too fast.
pub const TOO_FAST: &str =
    "You sent this very fast, so it is not sent yet. Wait a few seconds, then send it again.";
/// The page was open too long.
pub const TOO_OLD: &str =
    "This page was open for a long time. Your message is not sent yet. Send it again.";
/// The trap or the stamp.
pub const NOT_SENT_YET: &str = "Your message is not sent yet. Send it again.";
/// A field has a problem.
pub const INVALID: &str = "Your message is not sent. Correct the field marked below.";
/// From another site, too large, or malformed.
pub const REFUSED: &str =
    "Your message is not sent. Write it in this form, then send it from this page.";
/// The stamp was used.
pub const ALREADY: &str = "This form was already sent, so it was not sent again. \
If you did not see \"Thank you\", send it again.";
/// A daily limit.
pub const LIMIT: &str = "Your message is not sent: this site got too many messages \
in the last 24 hours. Try again tomorrow.";
/// The storage or the provider failed.
pub const UNAVAILABLE: &str = "Your message is not sent. Try again in a few minutes.";
/// No key for the stamp.
pub const UNREADY: &str = "Messages cannot be sent now. Try again in a few minutes.";
/// The outcome of the send is unknown.
pub const MAYBE: &str = "The email service did not confirm the send, so your message was \
maybe sent. If you send it again, the team may get two copies.";

/// Where the focus goes on a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// The message field (a new form).
    Message,
    /// The email field (the rotation form, whose message is written).
    Email,
    /// The field of a problem.
    Field(&'static str),
    /// The Send button: the action is to send again.
    Send,
    /// The notice: sending again does not help now.
    Notice,
}

impl Outcome {
    /// The HTTP status.
    pub fn status(&self) -> u16 {
        match self {
            Self::Form | Self::Sent => 200,
            Self::MaybeSent => 202,
            Self::NotSentYet => 400,
            Self::Refused(status) => *status,
            Self::AlreadySent => 409,
            Self::Invalid(_) | Self::TooFast | Self::TooOld => 422,
            Self::DailyLimit => 429,
            Self::Unready | Self::Unavailable => 503,
        }
    }

    /// The text above the form, if any.
    pub fn notice(&self) -> Option<&'static str> {
        Some(match self {
            Self::Form | Self::Sent => return None,
            Self::Unready => UNREADY,
            Self::Invalid(_) => INVALID,
            Self::TooFast => TOO_FAST,
            Self::TooOld => TOO_OLD,
            Self::NotSentYet => NOT_SENT_YET,
            Self::Refused(_) => REFUSED,
            Self::AlreadySent => ALREADY,
            Self::DailyLimit => LIMIT,
            Self::Unavailable => UNAVAILABLE,
            Self::MaybeSent => MAYBE,
        })
    }

    /// Where the focus goes. `rotation` with a written message starts on
    /// the address.
    pub fn focus(&self, rotation: bool) -> Focus {
        match self {
            Self::Form | Self::Refused(_) if rotation => Focus::Email,
            Self::Form | Self::Refused(_) => Focus::Message,
            Self::Invalid(problem) => Focus::Field(problem.field_id()),
            Self::TooFast | Self::TooOld | Self::NotSentYet | Self::AlreadySent => Focus::Send,
            Self::Unready | Self::DailyLimit | Self::Unavailable | Self::MaybeSent | Self::Sent => {
                Focus::Notice
            }
        }
    }

    /// The `Retry-After` of the answer, if any.
    pub fn retry_after(&self) -> Option<&'static str> {
        // The window slides, so after one day no counted message is in it.
        (*self == Self::DailyLimit).then_some("86400")
    }
}
