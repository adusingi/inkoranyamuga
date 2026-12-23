//! The two pages of the message form: `/contact` (with its rotation mode)
//! and the correction page `/entry/{id}/suggest`. Both post the same
//! `forms` definition ([`crate::account::message::FORM`]); the fields are
//! written here in the look of the site, and the stamp and the trap come
//! from `Form::hidden_fields`. Every answer is `no-store`
//! ([`super::account::finish`]); the correction page is not indexed.

use askama::Template;
use askama::filters::HtmlSafe;
use ink_core::Index;

pub use super::message_outcome::{Focus, Outcome};

use super::PageReply;
use super::account::answer;
use super::layout::Layout;
use super::view::{self, EntryView};
use crate::account::message::{FORM, Typed, Which};
use crate::account::message_mail::EntryFacts;

/// The default message of the rotation form.
pub const ROTATION_MESSAGE: &str = "I need to rotate my API key for this account. Please revoke the current key and send instructions for issuing a new one.";

/// The HTML of `Form::hidden_fields` of the kit: the stamp and the trap,
/// every value escaped by the kit, so askama writes it as it is.
pub struct KitHtml(String);

impl std::fmt::Display for KitHtml {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl HtmlSafe for KitHtml {}

/// The hidden fields of one page for `stamp` (a new stamp for each page).
pub fn hidden_fields(stamp: &forms::Stamp) -> KitHtml {
    KitHtml(FORM.hidden_fields(stamp, "message-"))
}

/// The form part of both pages.
pub struct FormView {
    /// The `action` of the form.
    pub action: String,
    /// The rotation form: the address is required.
    pub rotation: bool,
    /// The correction page.
    pub correction: bool,
    /// What the visitor typed.
    pub typed: Typed,
    /// What the page says, and where the focus goes.
    pub outcome: Outcome,
    /// The stamp and the trap; `None` when the page cannot make a stamp.
    pub hidden: Option<KitHtml>,
}

impl FormView {
    /// The text above the form.
    pub fn notice(&self) -> Option<&'static str> {
        self.outcome.notice()
    }

    /// A notice that is not an error: the message was maybe sent.
    pub fn notice_warn(&self) -> bool {
        self.outcome == Outcome::MaybeSent
    }

    fn focus(&self) -> Focus {
        self.outcome.focus(self.rotation)
    }

    /// The problem text of field `which`, if it has one.
    fn problem(&self, which: Which) -> Option<String> {
        match self.outcome {
            Outcome::Invalid(problem) if problem.which == which => Some(problem.text()),
            _ => None,
        }
    }

    /// The problem of the message field.
    pub fn message_problem(&self) -> Option<String> {
        self.problem(Which::Message)
    }

    /// The problem of the email field.
    pub fn email_problem(&self) -> Option<String> {
        self.problem(Which::Email)
    }

    /// The message field has the focus.
    pub fn focus_message(&self) -> bool {
        self.focus() == Focus::Message || self.focus() == Focus::Field("message-text")
    }

    /// The email field has the focus.
    pub fn focus_email(&self) -> bool {
        self.focus() == Focus::Email || self.focus() == Focus::Field("message-email")
    }

    /// The Send button has the focus.
    pub fn focus_send(&self) -> bool {
        self.focus() == Focus::Send
    }

    /// The notice has the focus.
    pub fn focus_notice(&self) -> bool {
        self.focus() == Focus::Notice
    }
}

/// `/contact`.
#[derive(Template)]
#[template(path = "contact.html")]
struct ContactPage {
    layout: Layout,
    count: Option<String>,
    sent: bool,
    form: FormView,
}

/// `/entry/{id}/suggest`.
#[derive(Template)]
#[template(path = "suggest.html")]
struct SuggestPage<'a> {
    layout: Layout,
    entry: EntryView<'a>,
    entry_href: String,
    /// The first part of a long definition, for its `<details>`.
    definition_start: Option<String>,
    sent: bool,
    form: FormView,
}

/// A definition longer than this many characters opens with `<details>`,
/// so that the form stays visible on a phone.
const SHORT_DEFINITION: usize = 240;

/// The answer of a message page: status, headers, `Retry-After`.
fn finish(page: &impl Template, outcome: Outcome, indexed: bool, origin: &str) -> PageReply {
    let mut out = answer(page, outcome.status(), !indexed, origin);
    if let Some(seconds) = outcome.retry_after() {
        out.headers.push(("retry-after", seconds));
    }
    out
}

/// `/contact` (or its rotation mode) with `typed` and `outcome`; `count`
/// is the number of terms, `None` when the dictionary did not load.
pub fn contact_page(
    origin: &str,
    count: Option<String>,
    rotation: bool,
    typed: Typed,
    outcome: Outcome,
    hidden: Option<KitHtml>,
) -> PageReply {
    let action = if rotation {
        "/contact?mode=api-key-rotation"
    } else {
        "/contact"
    };
    let page = ContactPage {
        layout: Layout::new(
            "Contact — Inkoranyamuga",
            "Write to the maintainers of the Inkoranyamuga Kinyarwanda IT dictionary.",
            origin,
            "/contact",
        ),
        count,
        sent: outcome == Outcome::Sent,
        form: FormView {
            action: action.to_owned(),
            rotation,
            correction: false,
            typed,
            outcome,
            hidden,
        },
    };
    finish(&page, outcome, true, origin)
}

/// The first values of `GET /contact?…`: the rotation text, and an
/// address from `email=`.
pub fn typed_from_query(query: &str) -> (bool, Typed) {
    let mut rotation = false;
    let mut typed = Typed::default();
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        match &*name {
            "mode" => rotation = value == "api-key-rotation",
            "email" if typed.email.is_empty() => typed.email = value.into_owned(),
            _ => {}
        }
    }
    if rotation {
        ROTATION_MESSAGE.clone_into(&mut typed.message);
    }
    (rotation, typed)
}

/// `/entry/{id}/suggest`; `None` when the dictionary has no entry `id`
/// (the caller answers the 404 page of today).
pub fn suggest_page(
    origin: &str,
    index: &Index,
    id: &str,
    typed: Typed,
    outcome: Outcome,
    hidden: Option<KitHtml>,
) -> Option<PageReply> {
    let entry = view::find(index, id)?;
    let entry_href = super::entry_path(entry.entry_id);
    let definition_start = (entry.definition.chars().count() > SHORT_DEFINITION).then(|| {
        let start: String = entry
            .definition
            .chars()
            .take(SHORT_DEFINITION / 2)
            .collect();
        format!("{}…", start.trim_end())
    });
    let page = SuggestPage {
        layout: Layout::new(
            format!("Suggest a correction: {} — Inkoranyamuga", entry.headword),
            format!("Suggest a correction of the entry {}.", entry.headword),
            origin,
            &format!("{entry_href}/suggest"),
        ),
        definition_start,
        sent: outcome == Outcome::Sent,
        form: FormView {
            action: format!("{entry_href}/suggest"),
            rotation: false,
            correction: true,
            typed,
            outcome,
            hidden,
        },
        entry,
        entry_href,
    };
    Some(finish(&page, outcome, false, origin))
}

/// The facts of entry `id` for the email, with the link of its page.
pub fn entry_facts<'a>(index: &'a Index, id: &str, origin: &str) -> Option<EntryFacts<'a>> {
    let entry = view::find(index, id)?;
    Some(EntryFacts {
        id: entry.entry_id,
        headword: entry.headword,
        link: format!("{origin}{}", super::entry_path(entry.entry_id)),
        english: entry.english,
        french: entry.french,
        definition: entry.definition,
    })
}
