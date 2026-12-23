//! The email of one message to the maintainers: a text part and an HTML
//! part with every value escaped, from the sender of the site to
//! `CONTACT_EMAIL`, with the visitor's address as reply-to when there is
//! one.
//!
//! Visitor text can imitate any line that comes after its start, never a
//! line before it. So the subject and the first lines (the entry id and
//! its link, the address) come BEFORE the visitor's text. In the text part
//! each line of the visitor starts with `> `, so the facts of the entry
//! after it cannot be imitated; in the HTML part the visitor's text is in
//! a framed block that escaped text cannot leave.

use askama::Template;
use mail_delivery::{InvalidInput, MailTransport, Message, PreparedRequest};

use super::message::{FieldProblem, MAX_CHARS, Typed, Which};
use super::subject;

/// The longest text of one fact in the mail, in characters; a longer one
/// ends with "…". Above every value of the dictionary today, so nothing
/// is cut; it bounds the size of the mail (`message_mail_tests.rs`).
const MAX_FACT_CHARS: usize = 800;

/// The entry of a correction, from the dictionary (never from the form).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryFacts<'a> {
    /// The public id, for example `rcha-it-000001`.
    pub id: &'a str,
    /// The Kinyarwanda headword.
    pub headword: &'a str,
    /// The English terms.
    pub english: Vec<&'a str>,
    /// The French terms.
    pub french: Vec<&'a str>,
    /// The Kinyarwanda definition.
    pub definition: &'a str,
    /// The address of the entry page, `https://host/entry/{id}`.
    pub link: String,
}

/// What a message is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum About<'a> {
    /// The contact form.
    Feedback,
    /// The rotation form (`/contact?mode=api-key-rotation`).
    Rotation,
    /// The correction page of one entry.
    Correction(EntryFacts<'a>),
}

impl About<'_> {
    /// The subject. Values pass [`subject::clean`], so the subject stays
    /// one line that `mail-delivery` accepts.
    pub fn subject(&self, typed: &Typed) -> String {
        match self {
            Self::Feedback => "[Inkoranyamuga] Feedback".to_owned(),
            Self::Rotation => format!(
                "[Inkoranyamuga] API key rotation request from {}",
                subject::clean(&typed.email)
            ),
            Self::Correction(entry) => format!(
                "[Inkoranyamuga] Correction: {} ({})",
                subject::clean(entry.headword),
                subject::clean(entry.id)
            ),
        }
    }

    fn title(&self) -> String {
        match self {
            Self::Feedback => "Feedback from the contact form".to_owned(),
            Self::Rotation => "API key rotation request".to_owned(),
            Self::Correction(entry) => format!("Correction of {}", entry.id),
        }
    }

    fn visitor_label(&self) -> &'static str {
        match self {
            Self::Correction(_) => "The visitor's suggestion",
            _ => "The visitor's message",
        }
    }

    fn entry(&self) -> Option<&EntryFacts<'_>> {
        match self {
            Self::Correction(entry) => Some(entry),
            _ => None,
        }
    }

    /// The plain-text part.
    pub fn text(&self, typed: &Typed) -> String {
        let mut out = format!("Inkoranyamuga — {}\n", self.title());
        if let Some(entry) = self.entry() {
            out.push_str(&format!("Entry: {}\n", entry.link));
        }
        out.push_str(&reply_line(typed));
        out.push_str(&format!(
            "\n{} (each of its lines starts with \"> \"):\n",
            self.visitor_label()
        ));
        for line in typed.message.split(line_break) {
            out.push_str(&format!("> {line}\n"));
        }
        if let Some(entry) = self.entry() {
            out.push_str("\n----- The entry today -----\n");
            for (label, value) in facts(entry) {
                out.push_str(&format!("{label}: {value}\n"));
            }
        }
        out
    }

    /// The HTML part: every value escaped by askama.
    ///
    /// # Errors
    ///
    /// The template failed.
    pub fn html(&self, typed: &Typed) -> askama::Result<String> {
        MessageMail {
            title: self.title(),
            link: self.entry().map(|entry| (entry.link.as_str(), entry.id)),
            email: &typed.email,
            visitor_label: self.visitor_label(),
            message: &typed.message,
            facts: self.entry().map(facts).unwrap_or_default(),
        }
        .render()
    }

    /// The message to `inbox`, with the visitor's address as reply-to when
    /// there is one, else none.
    ///
    /// # Errors
    ///
    /// The field that `mail-delivery` refused: the address as reply-to, or
    /// the message as too long (the only size that the visitor controls).
    pub fn message(&self, id: &str, inbox: &str, typed: &Typed) -> Result<Message, FieldProblem> {
        let too_long = FieldProblem {
            which: Which::Message,
            problem: forms::Problem::TooLong { max: MAX_CHARS },
        };
        let html = self.html(typed).map_err(|_| too_long)?;
        let message = Message::new(id, inbox, self.subject(typed), self.text(typed), Some(html))
            .map_err(|_| too_long)?;
        if typed.email.is_empty() {
            return Ok(message);
        }
        message
            .with_reply_to(typed.email.as_str())
            .map_err(|_| FieldProblem {
                which: Which::Email,
                problem: forms::Problem::Email,
            })
    }
}

/// The request of `message` for `transport`; `mail-delivery` checks the
/// size of the whole message here.
///
/// # Errors
///
/// `Some(problem)` when the message is too large; `None` for any other
/// refusal (the page says that the send failed).
pub fn prepare(
    transport: &MailTransport,
    message: &Message,
) -> Result<PreparedRequest, Option<FieldProblem>> {
    transport.prepare(message).map_err(|error| match error {
        InvalidInput::MessageTooLarge | InvalidInput::RequestTooLarge => Some(FieldProblem {
            which: Which::Message,
            problem: forms::Problem::TooLong { max: MAX_CHARS },
        }),
        _ => None,
    })
}

/// A character that a mail reader can show as a new line: each one
/// starts a new line with `> `, so no line of the visitor is without it.
fn line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// The line with the address, or the line that says there is none.
fn reply_line(typed: &Typed) -> String {
    if typed.email.is_empty() {
        "The visitor left no email address.\n".to_owned()
    } else {
        format!("Reply to: {}\n", typed.email)
    }
}

/// The facts of the entry, each cut to [`MAX_FACT_CHARS`].
fn facts(entry: &EntryFacts<'_>) -> Vec<(&'static str, String)> {
    vec![
        ("Entry ID", cut(entry.id)),
        ("Headword", cut(entry.headword)),
        ("English", cut(&entry.english.join(" · "))),
        ("Français", cut(&entry.french.join(" · "))),
        ("Definition", cut(entry.definition)),
    ]
}

fn cut(text: &str) -> String {
    match text.char_indices().nth(MAX_FACT_CHARS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// The HTML part (`templates/mail/message.html`).
#[derive(Template)]
#[template(path = "mail/message.html")]
struct MessageMail<'a> {
    title: String,
    /// The address and the id of the entry.
    link: Option<(&'a str, &'a str)>,
    email: &'a str,
    visitor_label: &'static str,
    message: &'a str,
    facts: Vec<(&'static str, String)>,
}

#[cfg(test)]
#[path = "message_mail_tests.rs"]
mod tests;
