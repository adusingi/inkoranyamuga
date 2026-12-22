//! The contact form: its fields, checks, subjects and texts as in the
//! Next.js app (`src/app/api/contact/route.ts`), and the message for
//! `mail-delivery`, with the visitor's address as reply-to.
//!
//! Changes to today, on purpose: everything in the HTML part is escaped
//! (today only `&`, `<`, `>`); a text part is sent too; the reply-to is
//! the visitor's address in lowercase (`mail-delivery` refuses capital
//! letters) without a display name; visitor text in the subject passes
//! [`super::subject::clean`].

use askama::Template;
use mail_delivery::{InvalidInput, MailTransport, Message, PreparedRequest};

use super::subject;

/// The purpose of the rotation form (`/contact?mode=api-key-rotation`).
pub const ROTATION: &str = "api_key_rotation";

/// What the visitor typed, kept as it is, so that a page with an error
/// shows it again. Its `Debug` shows only lengths: no name, address or
/// text of a visitor (rule of the map).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ContactForm {
    /// `purpose` is `api_key_rotation`.
    pub rotation: bool,
    /// `entryId`.
    pub entry_id: String,
    /// `suggestedTerm`.
    pub suggested_term: String,
    /// `name`.
    pub name: String,
    /// `email`.
    pub email: String,
    /// `message`.
    pub message: String,
}

impl std::fmt::Debug for ContactForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContactForm")
            .field("rotation", &self.rotation)
            .field("entry_id_bytes", &self.entry_id.len())
            .field("suggested_term_bytes", &self.suggested_term.len())
            .field("name_bytes", &self.name.len())
            .field("email_bytes", &self.email.len())
            .field("message_bytes", &self.message.len())
            .finish()
    }
}

/// Why the form is refused; the texts of today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// The name has fewer than 2 characters.
    Name,
    /// The address is not `x@y.z` (or `mail-delivery` refuses it as a
    /// reply-to).
    Email,
    /// The message has fewer than 10 characters.
    Message,
    /// The message is larger than `mail-delivery` accepts (16 KiB).
    TooLong,
}

impl Invalid {
    /// The text on the page.
    pub fn text(self) -> &'static str {
        match self {
            Self::Name => "Name is required.",
            Self::Email => "Valid email required.",
            Self::Message => "Message must be at least 10 characters.",
            Self::TooLong => "The message is too long. Shorten it, then send it again.",
        }
    }

    /// The `id` of the field to fix, for the focus and `aria-invalid`.
    pub fn field(self) -> &'static str {
        match self {
            Self::Name => "contact-name",
            Self::Email => "contact-email",
            Self::Message | Self::TooLong => "contact-message",
        }
    }
}

impl ContactForm {
    /// The fields of a urlencoded body; `None` when a field comes twice.
    pub fn parse(body: &str) -> Option<Self> {
        let names = [
            "purpose",
            "entryId",
            "suggestedTerm",
            "name",
            "email",
            "message",
        ];
        let [purpose, entry_id, suggested_term, name, email, message] =
            super::form::fields(body, names)?;
        Some(Self {
            rotation: purpose == ROTATION,
            entry_id,
            suggested_term,
            name,
            email,
            message,
        })
    }

    /// The checks of today, in their order.
    ///
    /// # Errors
    ///
    /// The first check that fails.
    pub fn check(&self) -> Result<(), Invalid> {
        if self.name.trim().chars().count() < 2 {
            return Err(Invalid::Name);
        }
        if !looks_like_address(self.email.trim()) {
            return Err(Invalid::Email);
        }
        if self.message.trim().chars().count() < 10 {
            return Err(Invalid::Message);
        }
        Ok(())
    }

    /// The entry id of a correction, when there is one.
    fn entry(&self) -> Option<&str> {
        let id = self.entry_id.trim();
        (!self.rotation && !id.is_empty()).then_some(id)
    }

    /// The subject of today, with visitor text cleaned.
    pub fn subject(&self) -> String {
        let name = match subject::clean(&self.name) {
            name if name.is_empty() => "a visitor".to_owned(),
            name => name,
        };
        if self.rotation {
            return format!("[Inkoranyamuga] API key rotation request from {name}");
        }
        match self.entry().map(subject::clean) {
            Some(id) if !id.is_empty() => format!("[Inkoranyamuga] Correction: {id}"),
            _ => format!("[Inkoranyamuga] Feedback from {name}"),
        }
    }

    /// The plain-text part.
    pub fn text(&self) -> String {
        let mail = self.mail();
        let mut out = format!(
            "Inkoranyamuga — {}\n\nRequest type: {}\n",
            mail.title, mail.kind
        );
        if let Some(id) = mail.entry_id {
            out.push_str(&format!("Entry ID: {id}\n"));
        }
        if let Some(term) = mail.suggested_term {
            out.push_str(&format!("Suggested term: {term}\n"));
        }
        out.push_str(&format!(
            "From: {} <{}>\n\n{}\n",
            mail.name, mail.email, mail.message
        ));
        out
    }

    /// The HTML part: every value escaped by askama.
    ///
    /// # Errors
    ///
    /// The template failed.
    pub fn html(&self) -> askama::Result<String> {
        self.mail().render()
    }

    fn mail(&self) -> ContactMail<'_> {
        let suggested = self.suggested_term.trim();
        ContactMail {
            title: if self.rotation {
                "API Key Rotation Request"
            } else {
                "Dictionary Feedback"
            },
            kind: if self.rotation {
                "API key rotation"
            } else {
                "Dictionary feedback"
            },
            entry_id: self.entry(),
            suggested_term: (!self.rotation && !suggested.is_empty()).then_some(suggested),
            name: self.name.trim(),
            email: self.email.trim(),
            message: self.message.trim(),
        }
    }

    /// The message to `inbox`, with the visitor's address in lowercase as
    /// reply-to. Call it after [`ContactForm::check`].
    ///
    /// # Errors
    ///
    /// `mail-delivery` refuses the reply-to ([`Invalid::Email`]); any other
    /// refusal of a field is [`Invalid::TooLong`] (the size of the text is
    /// the only part that the visitor controls).
    pub fn message(&self, id: &str, inbox: &str) -> Result<Message, Invalid> {
        let html = self.html().map_err(|_| Invalid::TooLong)?;
        let message = Message::new(id, inbox, self.subject(), self.text(), Some(html))
            .map_err(|_| Invalid::TooLong)?;
        message
            .with_reply_to(self.email.trim().to_lowercase())
            .map_err(|error| match error {
                InvalidInput::ReplyTo => Invalid::Email,
                _ => Invalid::TooLong,
            })
    }
}

/// The request of `message` for `transport`. `mail-delivery` checks the
/// size of the whole message here, not in `Message::new`.
///
/// # Errors
///
/// `Some(Invalid::TooLong)` when the message is larger than the kit
/// accepts; `None` for any other refusal (the page says that the send
/// failed).
pub fn prepare(
    transport: &MailTransport,
    message: &Message,
) -> Result<PreparedRequest, Option<Invalid>> {
    transport.prepare(message).map_err(|error| match error {
        InvalidInput::MessageTooLarge | InvalidInput::RequestTooLarge => Some(Invalid::TooLong),
        _ => None,
    })
}

/// `/^[^\s@]+@[^\s@]+\.[^\s@]+$/` of today: one `@`, no white space, and a
/// dot in the domain with text on both sides.
fn looks_like_address(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let clean =
        |part: &str| !part.is_empty() && !part.contains('@') && !part.contains(char::is_whitespace);
    let dotted = domain
        .char_indices()
        .any(|(i, c)| c == '.' && i > 0 && i + 1 < domain.len());
    clean(local) && clean(domain) && dotted
}

/// The HTML part of a contact message (`templates/mail/contact.html`).
#[derive(Template)]
#[template(path = "mail/contact.html")]
struct ContactMail<'a> {
    title: &'static str,
    kind: &'static str,
    entry_id: Option<&'a str>,
    suggested_term: Option<&'a str>,
    name: &'a str,
    email: &'a str,
    message: &'a str,
}

#[cfg(test)]
#[path = "contact_tests.rs"]
mod tests;
