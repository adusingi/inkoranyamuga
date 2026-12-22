//! The pages of sign-in, keys and contact, rendered natively: the strict
//! policy with no inline code, `no-store`, only the origin as referrer on
//! sign-in pages,
//! escaping of every value, the hidden fields and the focus after an
//! error.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use ink_worker::account::contact::{ContactForm, Invalid};
use ink_worker::account::keys::KeyRow;
use ink_worker::pages::account::{self as views, CodeState, Confirm, Notice};
use ink_worker::pages::contact_view::{ContactOutcome, contact_page};
use ink_worker::pages::keys_view::{KeysState, key_notices, keys_page};
use ink_worker::pages::{CSP, PageReply};

const ORIGIN: &str = "https://ink.test";
const EVIL: &str = "<script>alert(1)</script>\"'&";

fn header<'a>(reply: &'a PageReply, name: &str) -> Option<&'a str> {
    reply
        .headers
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

/// The rules of every page of tests/pages.rs, and `no-store`.
fn strict(name: &str, reply: &PageReply) {
    assert_eq!(
        header(reply, "content-security-policy"),
        Some(CSP),
        "{name}"
    );
    assert_eq!(header(reply, "cache-control"), Some("no-store"), "{name}");
    let html = reply.body.to_lowercase();
    assert!(
        !html.contains(" style=") && !html.contains("<style"),
        "{name}"
    );
    for (i, _) in html.match_indices("<script") {
        let tag = &html[i..i + html[i..].find('>').unwrap()];
        assert!(
            tag.contains(" src=\"/assets/js/"),
            "{name}: inline script {tag}"
        );
    }
    assert!(!html.contains("<script>alert"), "{name}: not escaped");
    assert!(
        !html.contains(" onclick=") && !html.contains("javascript:"),
        "{name}"
    );
}

fn rows() -> Vec<KeyRow> {
    vec![
        KeyRow {
            id: 2,
            name: EVIL.to_owned(),
            hint: "ink_live_abcd".to_owned(),
            created_at: 1_766_361_600,
            last_used_at: Some(1_766_365_200),
            revoked_at: None,
        },
        KeyRow {
            id: 1,
            name: "old".to_owned(),
            hint: "ink_live_wxyz".to_owned(),
            created_at: 1_766_000_000,
            last_used_at: None,
            revoked_at: Some(1_766_361_600),
        },
    ]
}

#[test]
fn the_sign_in_pages_are_strict_and_send_only_the_origin_as_referrer() {
    let confirm = Confirm {
        principal: EVIL,
        id: "abc",
        token: "0123",
        nonce: "4567",
    };
    let pages = [
        (
            "code",
            views::code_page(ORIGIN, CodeState::Sent, "/get-api-key"),
        ),
        (
            "refused code",
            views::code_page(ORIGIN, CodeState::Refused, "/get-api-key"),
        ),
        ("confirm", views::confirm_page(ORIGIN, &confirm)),
        ("link gone", views::notice(ORIGIN, Notice::LinkGone)),
        ("signed out", views::notice(ORIGIN, Notice::SignedOut)),
    ];
    for (name, reply) in &pages {
        strict(name, reply);
        assert_eq!(
            header(&views::finish(reply.clone()), "referrer-policy"),
            Some("strict-origin"),
            "{name}"
        );
        assert_eq!(header(reply, "x-robots-tag"), Some("noindex"), "{name}");
    }
    assert_eq!(pages[1].1.status, 400);
    assert!(pages[1].1.body.contains(views::REFUSED));
    assert!(pages[1].1.body.contains("aria-invalid=\"true\""));
}

#[test]
fn the_confirm_page_names_the_address_and_loads_only_its_script() {
    let reply = views::confirm_page(
        ORIGIN,
        &Confirm {
            principal: "a@example.org",
            id: "id-1",
            token: "tok",
            nonce: "non",
        },
    );
    let html = &reply.body;
    assert!(html.contains("Sign in as a@example.org</button>"));
    for field in [
        "name=\"id\" value=\"id-1\"",
        "name=\"token\" value=\"tok\"",
        "name=\"principal\" value=\"a@example.org\"",
        "name=\"nonce\" value=\"non\"",
    ] {
        assert!(html.contains(field), "{field}");
    }
    // Enabled in the HTML (it works without JavaScript); the script
    // disables it at once and enables it after a user action.
    assert!(!html.contains(" disabled"));
    let button = html.find("id=\"confirm-sign-in\"").unwrap();
    let script = html.find("/assets/js/confirm.js?v=").unwrap();
    assert!(button < script, "the script runs after the button exists");
}

#[test]
fn a_refused_address_keeps_the_text_and_takes_the_focus() {
    let reply = views::sign_in_form(
        ORIGIN,
        400,
        Some("Enter a valid email address."),
        EVIL,
        "/get-api-key",
    );
    strict("sign-in form", &reply);
    assert_eq!(reply.status, 400);
    assert!(reply.body.contains("role=\"alert\""));
    assert!(
        reply
            .body
            .contains("aria-invalid=\"true\" aria-describedby=\"key-email-error\" autofocus")
    );
    assert!(reply.body.contains("name=\"next\" value=\"/get-api-key\""));
}

#[test]
fn the_key_page_lists_escapes_and_guards() {
    let rows = rows();
    let state = KeysState {
        principal: "reader@example.org",
        csrf: "c0ffee",
        rows: &rows,
        new_key: Some("ink_live_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"),
        notice: None,
        name: "",
    };
    let reply = keys_page(ORIGIN, 200, &state);
    strict("keys", &reply);
    let html = &reply.body;
    assert!(html.contains("value=\"ink_live_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\" aria-describedby=\"new-key-note\" autofocus"));
    assert!(html.contains("Copy it now; it is not shown again."));
    assert!(
        html.contains("name=\"seen\" value=\"2\""),
        "the newest active key"
    );
    assert_eq!(html.matches("name=\"csrf\" value=\"c0ffee\"").count(), 4);
    assert!(html.contains("Your current key stops working when you make a new one."));
    assert!(html.contains("ink_live_abcd…") && html.contains("ink_live_wxyz…"));
    assert!(html.contains("2025-12-22 01:00 UTC") && html.contains("never"));
    assert_eq!(
        html.matches("name=\"action\" value=\"revoke\"").count(),
        1,
        "only active keys"
    );
    assert!(html.contains("name=\"id\" value=\"2\""));
}

#[test]
fn a_key_page_message_takes_the_focus() {
    let state = KeysState {
        principal: "reader@example.org",
        csrf: "c0ffee",
        rows: &[],
        new_key: None,
        notice: Some(key_notices::MAYBE),
        name: "typed",
    };
    let reply = keys_page(ORIGIN, 503, &state);
    assert_eq!(reply.status, 503);
    assert!(
        reply
            .body
            .contains("role=\"alert\" tabindex=\"-1\" autofocus>A key was maybe made")
    );
    assert!(reply.body.contains("name=\"seen\" value=\"none\""));
    assert!(reply.body.contains("value=\"typed\""));
    assert!(!reply.body.contains("stops working"));
}

#[test]
fn the_contact_page_keeps_what_was_typed() {
    let form = ContactForm {
        entry_id: EVIL.to_owned(),
        name: EVIL.to_owned(),
        email: "a@b".to_owned(),
        message: format!("{EVIL}</textarea>"),
        ..ContactForm::default()
    };
    let reply = contact_page(
        ORIGIN,
        Some("1,356".to_owned()),
        form.clone(),
        ContactOutcome::Invalid(Invalid::Email),
    );
    strict("contact", &reply);
    assert_eq!(reply.status, 400);
    assert!(reply.body.contains("Valid email required."));
    assert!(reply.body.contains(
        "value=\"a@b\" aria-invalid=\"true\" aria-describedby=\"contact-error\" autofocus"
    ));
    assert!(!reply.body.contains("</textarea></textarea>"));
    let busy = contact_page(
        ORIGIN,
        Some("1,356".to_owned()),
        form.clone(),
        ContactOutcome::TooMany,
    );
    assert_eq!(
        (busy.status, header(&busy, "retry-after")),
        (429, Some("60"))
    );
    let failed = contact_page(
        ORIGIN,
        Some("1,356".to_owned()),
        form,
        ContactOutcome::Failed,
    );
    assert_eq!(failed.status, 503);
    assert!(failed.body.contains("Failed to send message.") && failed.body.contains("a@b"));
}

#[test]
fn the_success_text_of_today() {
    let sent = contact_page(
        ORIGIN,
        Some("1,356".to_owned()),
        ContactForm::default(),
        ContactOutcome::Sent,
    );
    assert!(
        sent.body.contains("Message sent") && sent.body.contains("we'll review your suggestion.")
    );
    let rotation = ContactForm {
        rotation: true,
        ..ContactForm::default()
    };
    let sent = contact_page(
        ORIGIN,
        Some("1,356".to_owned()),
        rotation,
        ContactOutcome::Sent,
    );
    assert!(
        sent.body
            .contains("we will review your API key rotation request.")
    );
    assert!(
        sent.body
            .contains("href=\"/contact?mode=api-key-rotation\"")
    );
}
