//! The pages after a limit, a send whose outcome is unknown, and a
//! dictionary that did not load: their status, headers and words.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use ink_worker::account::contact::ContactForm;
use ink_worker::pages::PageReply;
use ink_worker::pages::account::{self as views, CodeState, Notice};
use ink_worker::pages::contact_view::{ContactOutcome, contact_page};

const ORIGIN: &str = "https://ink.test";

fn header<'a>(reply: &'a PageReply, name: &str) -> Option<&'a str> {
    reply
        .headers
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

#[test]
fn too_many_sign_in_requests_is_a_429_page_with_retry_after() {
    let reply = views::notice(ORIGIN, Notice::TooMany);
    assert_eq!(reply.status, 429);
    assert_eq!(header(&reply, "retry-after"), Some("60"));
    assert_eq!(header(&reply, "cache-control"), Some("no-store"));
    assert!(reply.body.contains("Too many sign-in requests"));
    assert!(reply.body.contains("role=\"alert\""));
}

#[test]
fn a_sign_in_email_that_maybe_left_keeps_the_code_form_and_says_so() {
    let reply = views::code_page(ORIGIN, CodeState::Unsure, "/get-api-key");
    assert_eq!(reply.status, 202);
    assert_eq!(header(&reply, "cache-control"), Some("no-store"));
    assert!(reply.body.contains("may not arrive"), "{}", reply.body);
    assert!(reply.body.contains("action=\"/sign-in/code\""));
    assert!(!reply.body.contains("aria-invalid"));
    let sent = views::code_page(ORIGIN, CodeState::Sent, "/get-api-key");
    assert_eq!(sent.status, 200);
    assert!(sent.body.contains(views::SENT));
    let refused = views::code_page(ORIGIN, CodeState::Refused, "/get-api-key");
    assert_eq!(refused.status, 400);
    assert!(refused.body.contains(views::REFUSED));
}

#[test]
fn a_contact_message_that_maybe_left_warns_of_a_copy_and_keeps_the_text() {
    let form = ContactForm {
        name: "Ana".to_owned(),
        email: "ana@example.org".to_owned(),
        message: "A typo in rcha-it-000001.".to_owned(),
        ..ContactForm::default()
    };
    let reply = contact_page(ORIGIN, None, form, ContactOutcome::MaybeSent);
    assert_eq!(reply.status, 202);
    assert!(reply.body.contains("maybe sent"), "{}", reply.body);
    assert!(reply.body.contains("two copies"));
    assert!(!reply.body.contains("Failed to send message."));
    assert!(reply.body.contains("A typo in rcha-it-000001."));
}

#[test]
fn the_contact_page_names_no_count_without_a_dictionary() {
    let without = contact_page(ORIGIN, None, ContactForm::default(), ContactOutcome::Form);
    assert_eq!(without.status, 200);
    assert!(!without.body.contains("1,356"));
    assert!(without.body.contains("Terms published by"));
    let with = contact_page(
        ORIGIN,
        Some("1,356".to_owned()),
        ContactForm::default(),
        ContactOutcome::Form,
    );
    assert!(with.body.contains("1,356 terms published by"));
}
