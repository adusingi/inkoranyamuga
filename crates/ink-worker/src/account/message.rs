//! The one message form of the site (ticket 10): `/contact` and the
//! correction page `/entry/{id}/suggest` post the same `forms` definition,
//! so the stamp, the trap and the daily limits are shared. It asks only
//! for what is necessary: the message (required) and an email address
//! (optional, only for an answer). The rotation form
//! (`/contact?mode=api-key-rotation`) needs the address.
//!
//! The kit crate `forms` checks the fields; this module gives the texts of
//! the problems and the typed values for the page.

use forms::sql::DailyLimits;
use forms::{Accepted, Entry, Field, Form, Problem};

/// The shortest message, in characters: "typo" is a useful suggestion.
pub const MIN_CHARS: u32 = 2;

/// The longest message, in characters. With the facts of the longest
/// entry and the worst escaping it still fits one message of
/// `mail-delivery` (`message_mail_tests.rs` proves it for every entry).
pub const MAX_CHARS: u32 = 1_000;

/// The name of the message field.
pub const MESSAGE: &str = "message";

/// The name of the email field.
pub const EMAIL: &str = "email";

/// The form of both pages. Its name binds the stamp and the daily limits.
pub const FORM: Form = Form::new(
    "contact",
    &[
        Field::text(MESSAGE, "Message")
            .required()
            .chars(MIN_CHARS, MAX_CHARS),
        Field::email(EMAIL, "Your email, only if you want an answer"),
    ],
);

/// The daily limits of both pages together: a person who corrects many
/// entries must not stop at 10 (ticket 10).
pub const DAILY: DailyLimits = match DailyLimits::new(30, 60, 200) {
    Ok(limits) => limits,
    Err(_) => panic!("daily limits out of range"),
};

/// What the visitor typed, kept so that a page shows it again. Its
/// `Debug` shows only lengths.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Typed {
    /// The message.
    pub message: String,
    /// The email address, or empty.
    pub email: String,
}

impl std::fmt::Debug for Typed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Typed")
            .field("message_chars", &self.message.chars().count())
            .field("email_chars", &self.email.chars().count())
            .finish()
    }
}

impl Typed {
    /// The values of a refused form, as typed.
    pub fn from_entry(entry: &Entry) -> Self {
        Self {
            message: entry.value(MESSAGE).unwrap_or("").to_owned(),
            email: entry.value(EMAIL).unwrap_or("").to_owned(),
        }
    }

    /// The checked values of an accepted form.
    pub fn from_accepted(accepted: &Accepted) -> Self {
        let values = accepted.values();
        Self {
            message: values.get(MESSAGE).unwrap_or("").to_owned(),
            email: values.get(EMAIL).unwrap_or("").to_owned(),
        }
    }
}

/// The field that a problem belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The message.
    Message,
    /// The email address.
    Email,
}

/// The problem of one field, for the page: the field gets the focus and
/// the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldProblem {
    /// The field.
    pub which: Which,
    /// What is wrong.
    pub problem: Problem,
}

impl FieldProblem {
    /// What the visitor reads under the field: what is wrong and what to
    /// do, never the value.
    pub fn text(&self) -> String {
        match (self.which, self.problem) {
            (Which::Message, Problem::Required) => "Write your message first.".to_owned(),
            (Which::Email, Problem::Required) => {
                "Enter your email address: we send the answer to it.".to_owned()
            }
            (Which::Email, _) => {
                "Enter an email address like name@example.com, or leave the field empty.".to_owned()
            }
            (_, Problem::TooShort { min }) => format!("Write at least {min} characters."),
            (_, Problem::TooLong { max }) => {
                format!("Use at most {max} characters. Make the text shorter.")
            }
            (_, Problem::TooManyLinks { max }) => {
                format!("Use at most {max} links (http://, https:// or www.). Remove the others.")
            }
            // The form has no box: `Unchecked` and `CheckboxValue` (forms
            // 0.5.0) never come; they get the general text.
            (_, Problem::Choice | Problem::Email | Problem::Unchecked | Problem::CheckboxValue) => {
                "Check this field.".to_owned()
            }
        }
    }

    /// The `id` of the field on the page.
    pub fn field_id(&self) -> &'static str {
        match self.which {
            Which::Message => "message-text",
            Which::Email => "message-email",
        }
    }
}

/// The first problem of a refused form, in the order of the page.
pub fn first_problem(entry: &Entry) -> Option<FieldProblem> {
    entry
        .problems()
        .next()
        .map(|(field, problem)| FieldProblem {
            which: if field.name == EMAIL {
                Which::Email
            } else {
                Which::Message
            },
            problem,
        })
}

/// The rotation form needs an address: the answer is the new key's way.
pub fn rotation_problem(typed: &Typed) -> Option<FieldProblem> {
    typed.email.is_empty().then_some(FieldProblem {
        which: Which::Email,
        problem: Problem::Required,
    })
}

#[cfg(test)]
#[path = "message_tests.rs"]
mod tests;
