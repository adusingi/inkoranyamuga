//! The two pages of the message form, rendered natively: the correction
//! page of an entry and `/contact`. The fields, one focus, the stamp and
//! the trap, the escaping, the text of every outcome (never "sent" when
//! nothing was sent), the typed text after a refusal, and the headers.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use std::rc::Rc;

use forms::{FormKeys, Problem};
use ink_core::{Dictionary, Index};
use ink_worker::account::message::{FORM, FieldProblem, Typed, Which};
use ink_worker::pages::account::finish;
use ink_worker::pages::message_view::{
    Outcome, contact_page, hidden_fields, suggest_page, typed_from_query,
};
use ink_worker::pages::{CSP, PageReply};

const ORIGIN: &str = "https://ink.test";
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

fn hidden() -> Option<ink_worker::pages::message_view::KitHtml> {
    let keys = FormKeys::new(&[7; 32]).unwrap();
    Some(hidden_fields(&keys.stamp(&FORM, 1_766_000_000).unwrap()))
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

fn header<'a>(reply: &'a PageReply, name: &str) -> Option<&'a str> {
    reply
        .headers
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

/// The one element with `autofocus`: its opening tag.
fn focused(html: &str) -> &str {
    assert_eq!(html.matches(" autofocus").count(), 1, "one focus");
    let at = html.find(" autofocus").unwrap();
    let start = html[..at].rfind('<').unwrap();
    &html[start..at]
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

#[test]
fn the_contact_page_asks_for_a_message_and_an_optional_address() {
    let (rotation, typed) = typed_from_query("email=a%40b.org");
    let reply = finish(contact_page(
        ORIGIN,
        Some("1,356".to_owned()),
        rotation,
        typed,
        Outcome::Form,
        hidden(),
    ));
    let html = &reply.body;
    assert_eq!((reply.status, header(&reply, "x-robots-tag")), (200, None));
    assert!(html.contains("<form method=\"post\" action=\"/contact\""));
    assert!(html.contains(">Message<span class=\"required-tag\">required</span>"));
    assert!(html.contains(">Your email, only if you want an answer</label>"));
    assert!(html.contains("value=\"a@b.org\""));
    assert!(html.contains("open it and click \"Suggest a correction\""));
    assert!(html.contains("1,356 terms published by"));
    assert!(focused(html).starts_with("<textarea id=\"message-text\""));
    assert_eq!(html.matches(" required").count(), 1);
    for gone in [
        "name=\"name\"",
        "entryId",
        "suggestedTerm",
        "Entry ID",
        "purpose",
    ] {
        assert!(!html.contains(gone), "{gone}");
    }
    let none = contact_page(
        ORIGIN,
        None,
        false,
        Typed::default(),
        Outcome::Form,
        hidden(),
    );
    assert!(none.body.contains("Terms published by") && !none.body.contains("1,356"));
}

#[test]
fn the_rotation_form_keeps_its_address_and_needs_the_email() {
    let (rotation, typed) = typed_from_query("mode=api-key-rotation");
    assert!(rotation && typed.message.starts_with("I need to rotate my API key"));
    let html = contact_page(ORIGIN, None, rotation, typed, Outcome::Form, hidden()).body;
    assert!(html.contains("<form method=\"post\" action=\"/contact?mode=api-key-rotation\""));
    assert!(html.contains(">Your email<span class=\"required-tag\">required</span>"));
    assert_eq!(html.matches(" required").count(), 2);
    assert!(focused(&html).starts_with("<input id=\"message-email\""));
    let sent = contact_page(ORIGIN, None, true, Typed::default(), Outcome::Sent, None).body;
    assert!(sent.contains("Your request was sent. We will review it."));
    assert!(sent.contains("href=\"/contact?mode=api-key-rotation\""));
}

#[test]
fn without_a_stamp_the_form_is_not_offered_as_working() {
    let reply = contact_page(
        ORIGIN,
        None,
        false,
        Typed::default(),
        Outcome::Unready,
        None,
    );
    assert_eq!(reply.status, 503);
    assert!(!reply.body.contains("form_stamp"));
    assert!(reply.body.contains("Messages cannot be sent now."));
}
