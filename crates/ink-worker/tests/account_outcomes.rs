//! The pages after a limit, a send whose outcome is unknown, and a
//! dictionary that did not load: their status, headers and words.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use ink_worker::account::contact::ContactForm;
use ink_worker::pages::account::{self as views, CodeState, Notice};
use ink_worker::pages::contact_view::{ContactOutcome, contact_page};
use ink_worker::pages::{self, PageReply, PageRequest};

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

#[test]
fn every_answer_of_an_account_path_sends_only_the_origin_as_referrer() {
    let link = PageRequest {
        method: "GET",
        path: "/sign-in/link",
        query: "id=a&token=b",
        origin: ORIGIN,
    };
    let answers = [
        ("429", pages::too_many(&link, 60)),
        ("500", views::server_error(ORIGIN, "/sign-in/link")),
        (
            "405",
            views::method_not_allowed(ORIGIN, "/sign-out", "POST"),
        ),
        ("413", views::notice(ORIGIN, Notice::TooLarge)),
        (
            "contact",
            contact_page(ORIGIN, None, ContactForm::default(), ContactOutcome::Form),
        ),
    ];
    for (name, reply) in answers {
        let status = reply.status;
        let reply = views::finish(reply);
        assert_eq!(reply.status, status, "{name}");
        assert_eq!(
            header(&reply, "referrer-policy"),
            Some("strict-origin"),
            "{name}"
        );
        assert_eq!(header(&reply, "cache-control"), Some("no-store"), "{name}");
        let policies = reply
            .headers
            .iter()
            .filter(|(n, _)| *n == "referrer-policy")
            .count();
        assert_eq!(policies, 1, "{name}: one policy header");
    }
}

fn typed() -> ContactForm {
    ContactForm {
        name: "Ana".to_owned(),
        email: "ana@example.org".to_owned(),
        message: "A typo in rcha-it-000001.".to_owned(),
        ..ContactForm::default()
    }
}

#[test]
fn the_daily_contact_limit_is_a_429_that_says_so_and_keeps_the_text() {
    let reply = contact_page(ORIGIN, None, typed(), ContactOutcome::DailyLimit);
    assert_eq!(reply.status, 429);
    assert_eq!(header(&reply, "cache-control"), Some("no-store"));
    // The window slides: after 24 hours every counted message is out of it.
    assert_eq!(header(&reply, "retry-after"), Some("86400"));
    assert!(
        reply.body.contains(
            "Too many messages in the last 24 hours, from your network or to this site. \
Your message was not sent. Try again tomorrow."
        ),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("role=\"alert\""));
    assert!(reply.body.contains("A typo in rcha-it-000001."));
}

#[test]
fn a_failed_contact_limit_sends_nothing_and_says_that_email_is_unavailable() {
    let reply = contact_page(ORIGIN, None, typed(), ContactOutcome::Unavailable);
    assert_eq!(reply.status, 503);
    assert_eq!(header(&reply, "retry-after"), None);
    assert!(
        reply.body.contains(
            "Email is unavailable. Your message was not sent. Try again in a few minutes."
        ),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("A typo in rcha-it-000001."));
}
