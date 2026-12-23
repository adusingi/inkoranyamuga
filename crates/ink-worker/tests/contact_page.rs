//! The `/contact` page of the message form, rendered natively: the
//! fields, the optional address, the rotation form and the page without a
//! stamp. The correction page of an entry: tests/message_pages.rs.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod message_host;

use ink_worker::account::message::Typed;
use ink_worker::pages::account::finish;
use ink_worker::pages::message_view::{Outcome, contact_page, typed_from_query};
use message_host::{ORIGIN, focused, header, hidden};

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
