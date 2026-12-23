//! The host of the message page tests: the stamp of the form, and the
//! lookups in a reply.
#![allow(dead_code, clippy::unwrap_used, reason = "each test file uses a part")]

use forms::FormKeys;
use ink_worker::account::message::FORM;
use ink_worker::pages::PageReply;
use ink_worker::pages::message_view::hidden_fields;

pub const ORIGIN: &str = "https://ink.test";

pub fn hidden() -> Option<ink_worker::pages::message_view::KitHtml> {
    let keys = FormKeys::new(&[7; 32]).unwrap();
    Some(hidden_fields(&keys.stamp(&FORM, 1_766_000_000).unwrap()))
}

pub fn header<'a>(reply: &'a PageReply, name: &str) -> Option<&'a str> {
    reply
        .headers
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

/// The one element with `autofocus`: its opening tag.
pub fn focused(html: &str) -> &str {
    assert_eq!(html.matches(" autofocus").count(), 1, "one focus");
    let at = html.find(" autofocus").unwrap();
    let start = html[..at].rfind('<').unwrap();
    &html[start..at]
}
