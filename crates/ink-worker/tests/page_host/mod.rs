//! The host of the page tests: the dictionary, and the pages as the glue
//! and the account handler draw them.
#![allow(dead_code, reason = "each test file uses a part")]

use std::rc::Rc;

use ink_core::{Dictionary, Index};
use ink_worker::account::message::{FORM, Typed};
use ink_worker::pages::message_view::{self, Outcome};
use ink_worker::pages::{self, PageReply, PageRequest};

pub const ORIGIN: &str = "https://ink.test";

/// The dictionary, built once for each test thread.
pub fn index() -> Rc<Index> {
    thread_local! {
        static INDEX: Rc<Index> = Rc::new(build());
    }
    INDEX.with(Rc::clone)
}

fn build() -> Index {
    let json = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/dictionary.json"
    ))
    .unwrap_or_else(|e| panic!("data/dictionary.json: {e}"));
    Index::new(Dictionary::from_json(&json).unwrap_or_else(|e| panic!("{e}")))
}

pub fn get_with(method: &str, target: &str, index: Option<&Rc<Index>>) -> PageReply {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    // The two GET pages of the account handler, as its glue draws them.
    let keys = forms::FormKeys::new(&[7; 32]).unwrap_or_else(|_| panic!("key"));
    let hidden = || {
        let stamp = keys
            .stamp(&FORM, 1_766_000_000)
            .unwrap_or_else(|_| panic!("stamp"));
        Some(message_view::hidden_fields(&stamp))
    };
    if let (Some(id), Some(index)) = (ink_worker::account::suggest_id(path), index) {
        let reply = message_view::suggest_page(
            ORIGIN,
            index,
            &id,
            Typed::default(),
            Outcome::Form,
            hidden(),
        );
        return reply.unwrap_or_else(|| panic!("{target}: no entry"));
    }
    match (method, path) {
        ("GET", "/contact") => {
            let count = index.map(|index| pages::terms_count(index));
            let (rotation, typed) = message_view::typed_from_query(query);
            return message_view::contact_page(
                ORIGIN,
                count,
                rotation,
                typed,
                Outcome::Form,
                hidden(),
            );
        }
        ("GET", "/get-api-key") => {
            return pages::account::sign_in_form(ORIGIN, 200, None, "", "/get-api-key");
        }
        _ => {}
    }
    let page =
        pages::route(method, path, query).unwrap_or_else(|| panic!("{target} is not a page"));
    let req = PageRequest {
        method,
        path,
        query,
        origin: ORIGIN,
    };
    pages::render(&page, &req, index)
}

pub fn get(target: &str) -> PageReply {
    get_with("GET", target, Some(&index()))
}

pub fn header<'a>(reply: &'a PageReply, name: &str) -> Option<&'a str> {
    reply
        .headers
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}
