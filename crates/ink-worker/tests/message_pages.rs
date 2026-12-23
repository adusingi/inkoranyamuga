//! The correction page of an entry, rendered natively, and the outcomes
//! that both message pages share. The fields, one focus, the stamp and
//! the trap, the escaping, the text of every outcome (never "sent" when
//! nothing was sent), the typed text after a refusal, and the headers.
//! The `/contact` page: tests/contact_page.rs.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod message_host;

use std::rc::Rc;

use forms::Problem;
use ink_core::{Dictionary, Index};
use ink_worker::account::message::{FieldProblem, Typed, Which};
use ink_worker::pages::account::finish;
use ink_worker::pages::message_view::{Outcome, contact_page, suggest_page};
use ink_worker::pages::{CSP, PageReply};
use message_host::{ORIGIN, focused, header, hidden};

const EVIL: &str = "<script>alert(1)</script>\"'&";

const DICTIONARY: &str = r#"[
 {"entry_id":"rcha-it-000001","headword_kin":"Mudasobwa","english_terms":["computer","PC"],
  "french_terms":["ordinateur"],"domain":"Hardware","definition_kin":"Igikoresho <cy'ikoranabuhanga>."},
 {"entry_id":"rcha-it-000002","headword_kin":"Ndende","english_terms":["long"],
  "french_terms":["long"],"domain":"D","definition_kin":"LONG"}]"#;

fn index() -> Rc<Index> {
    let long = format!("Intangiriro {}", "ijambo ".repeat(60));
    let json = DICTIONARY.replace("LONG", &long);
    Rc::new(Index::new(Dictionary::from_json(&json).unwrap()))
}

fn typed() -> Typed {
    Typed {
        message: format!("{EVIL}</textarea> typo"),
        email: "ana@example.org".to_owned(),
    }
}

fn suggest(typed: Typed, outcome: Outcome) -> PageReply {
    let reply = suggest_page(ORIGIN, &index(), "rcha-it-000001", typed, outcome, hidden());
    finish(reply.unwrap())
}

#[test]
fn the_correction_page_shows_the_entry_and_one_required_field() {
    let reply = suggest(Typed::default(), Outcome::Form);
    let html = &reply.body;
    assert_eq!(reply.status, 200);
    assert_eq!(header(&reply, "cache-control"), Some("no-store"));
    assert_eq!(header(&reply, "x-robots-tag"), Some("noindex"));
    assert_eq!(header(&reply, "content-security-policy"), Some(CSP));
    assert!(html.contains("<h1 class=\"suggest-title\">Suggest a correction</h1>"));
    for fact in ["Mudasobwa", "rcha-it-000001", "computer · PC", "ordinateur"] {
        assert!(html.contains(fact), "{fact}");
    }
    assert!(html.contains("Igikoresho &#60;cy&#39;ikoranabuhanga&#62;."));
    assert!(html.contains("<form method=\"post\" action=\"/entry/rcha-it-000001/suggest\""));
    assert!(html.contains(">What should change?<span class=\"required-tag\">required</span>"));
    assert!(html.contains(">Your email, only if you want an answer</label>"));
    assert!(focused(html).starts_with("<textarea id=\"message-text\" name=\"message\""));
    assert!(html.contains("required minlength=\"2\" maxlength=\"1000\""));
    assert_eq!(html.matches(" required").count(), 1, "only the message");
    assert!(html.contains("name=\"form_stamp\" value=\"1.1766000000."));
    assert!(html.contains("<div class=\"message-trap\" hidden>"));
    assert!(html.contains(">Send</button>"));
    assert!(
        html.contains("href=\"/entry/rcha-it-000001\""),
        "back to the entry"
    );
    for gone in ["name=\"name\"", "entryId", "suggestedTerm", "<details"] {
        assert!(!html.contains(gone), "{gone}");
    }
}

#[test]
fn a_long_definition_opens_with_details_and_an_unknown_id_has_no_page() {
    let reply = suggest_page(
        ORIGIN,
        &index(),
        "rcha-it-000002",
        Typed::default(),
        Outcome::Form,
        hidden(),
    );
    let html = reply.unwrap().body;
    assert!(html.contains("<details class=\"suggest-definition\">"));
    assert!(html.contains("<span class=\"suggest-start\">Intangiriro ijambo"));
    assert!(html.contains("Show the whole definition"));
    let missing = suggest_page(
        ORIGIN,
        &index(),
        "rcha-it-999999",
        Typed::default(),
        Outcome::Form,
        hidden(),
    );
    assert!(missing.is_none());
}

#[test]
fn a_refusal_keeps_the_text_says_what_to_do_and_moves_the_focus() {
    let cases = [
        (
            Outcome::TooFast,
            422,
            "You sent this very fast, so it is not sent yet. Wait a few seconds, then send it again.",
        ),
        (
            Outcome::TooOld,
            422,
            "This page was open for a long time. Your message is not sent yet. Send it again.",
        ),
        (
            Outcome::NotSentYet,
            400,
            "Your message is not sent yet. Send it again.",
        ),
        (
            Outcome::AlreadySent,
            409,
            "This form was already sent, so it was not sent again. If you did not see &#34;Thank you&#34;, send it again.",
        ),
    ];
    for (outcome, status, text) in cases {
        let reply = suggest(typed(), outcome);
        let html = &reply.body;
        assert_eq!(reply.status, status, "{outcome:?}");
        assert!(
            html.contains(&format!("role=\"alert\" tabindex=\"-1\">{text}</p>")),
            "{outcome:?}: {html}"
        );
        assert_eq!(
            focused(html),
            "<button type=\"submit\" class=\"button-submit button-send\" id=\"message-send\""
        );
        assert!(html.contains("autofocus aria-describedby=\"message-notice\""));
        assert!(html.contains("&#60;script&#62;alert(1)&#60;/script&#62;&#34;&#39;&#38;&#60;/textarea&#62; typo</textarea>"));
        assert!(!html.contains("<script>alert"), "escaped");
        assert!(html.contains("value=\"ana@example.org\""));
        assert!(html.contains("name=\"form_stamp\""), "a new stamp");
    }
}

#[test]
fn a_field_problem_is_at_its_field_with_the_focus() {
    let problem = FieldProblem {
        which: Which::Email,
        problem: Problem::Email,
    };
    let reply = suggest(typed(), Outcome::Invalid(problem));
    let html = &reply.body;
    assert_eq!(reply.status, 422);
    assert!(html.contains("Your message is not sent. Correct the field marked below."));
    let tag = focused(html);
    assert!(tag.starts_with("<input id=\"message-email\""), "{tag}");
    assert!(tag.contains("aria-invalid=\"true\" aria-describedby=\"message-email-error\""));
    assert!(html.contains("<p class=\"field-error\" id=\"message-email-error\">Enter an email address like name@example.com, or leave the field empty.</p>"));
    let short = FieldProblem {
        which: Which::Message,
        problem: Problem::TooShort { min: 2 },
    };
    let html = suggest(typed(), Outcome::Invalid(short)).body;
    let tag = focused(&html);
    assert!(tag.starts_with("<textarea id=\"message-text\""), "{tag}");
    assert!(
        tag.contains("aria-describedby=\"message-text-hint message-text-error\"")
            && tag.contains("aria-invalid=\"true\"")
    );
}

#[test]
fn the_limits_and_failures_say_not_sent_and_keep_the_text() {
    let cases = [
        (
            Outcome::DailyLimit,
            429,
            "Your message is not sent: this site got too many messages in the last 24 hours. Try again tomorrow.",
        ),
        (
            Outcome::Unavailable,
            503,
            "Your message is not sent. Try again in a few minutes.",
        ),
        (
            Outcome::Unready,
            503,
            "Messages cannot be sent now. Try again in a few minutes.",
        ),
        (
            Outcome::Refused(403),
            403,
            "Your message is not sent. Write it in this form, then send it from this page.",
        ),
        (
            Outcome::MaybeSent,
            202,
            "your message was maybe sent. If you send it again, the team may get two copies.",
        ),
    ];
    for (outcome, status, text) in cases {
        let reply = suggest(typed(), outcome);
        assert_eq!(reply.status, status, "{outcome:?}");
        assert!(reply.body.contains(text), "{outcome:?}");
        assert!(reply.body.contains("typo</textarea>"), "{outcome:?}");
    }
    let limit = suggest(typed(), Outcome::DailyLimit);
    assert_eq!(header(&limit, "retry-after"), Some("86400"));
    assert!(
        focused(&limit.body).starts_with("<p class=\"notice notice-bad\" id=\"message-notice\"")
    );
}

#[test]
fn only_a_send_says_thank_you_and_links_back_to_the_entry() {
    let reply = suggest(Typed::default(), Outcome::Sent);
    let html = &reply.body;
    assert_eq!(reply.status, 200);
    assert!(html.contains("<h1 class=\"suggest-title\" role=\"status\">Thank you</h1>"));
    assert_eq!(
        focused(html),
        "<a href=\"/entry/rcha-it-000001\" class=\"text-link\""
    );
    assert!(html.contains(">Back to Mudasobwa</a>"));
    assert!(!html.contains("<form") && !html.contains("form_stamp"));
    let all = [
        Outcome::Form,
        Outcome::Unready,
        Outcome::TooFast,
        Outcome::TooOld,
        Outcome::NotSentYet,
        Outcome::Refused(413),
        Outcome::AlreadySent,
        Outcome::DailyLimit,
        Outcome::Unavailable,
        Outcome::MaybeSent,
        Outcome::Invalid(FieldProblem {
            which: Which::Message,
            problem: Problem::Required,
        }),
    ];
    for outcome in all {
        for html in [
            suggest(typed(), outcome).body,
            contact_page(ORIGIN, None, false, typed(), outcome, hidden()).body,
        ] {
            assert!(
                !html.contains(">Thank you</") && !html.contains("was sent to"),
                "{outcome:?}"
            );
        }
    }
}
