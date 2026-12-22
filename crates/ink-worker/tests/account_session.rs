//! The key page: "Sign out everywhere" (review L3) with its sentence and
//! the page after it, and the copy button of the new key.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use ink_worker::pages::account::{self as views, Notice};
use ink_worker::pages::keys_view::{KeysState, keys_page};

const ORIGIN: &str = "https://ink.test";

#[test]
fn the_key_page_has_a_sign_out_everywhere_form_with_its_sentence() {
    let state = KeysState {
        principal: "reader@example.org",
        csrf: "c0ffee",
        rows: &[],
        new_key: None,
        notice: None,
        name: "",
    };
    let html = keys_page(ORIGIN, 200, &state).body;
    let form = &html[html.find("name=\"scope\"").unwrap() - 200..];
    assert!(form.contains("action=\"/sign-out\""), "{form}");
    assert!(html.contains("name=\"scope\" value=\"everywhere\""));
    assert!(html.contains("Sign out everywhere</button>"));
    assert!(html.contains("Your API keys keep working."));
    assert_eq!(html.matches("action=\"/sign-out\"").count(), 2);
}

#[test]
fn the_page_after_it_says_that_every_browser_is_signed_out() {
    let reply = views::notice(ORIGIN, Notice::SignedOutEverywhere);
    assert_eq!(reply.status, 200);
    assert!(reply.body.contains("All your browsers are signed out."));
    assert!(reply.body.contains("Your API keys keep working."));
    assert!(reply.body.contains("role=\"status\""));
}

#[test]
fn the_new_key_has_the_copy_button_of_the_api_pages() {
    let key = "ink_live_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    let state = KeysState {
        principal: "reader@example.org",
        csrf: "c0ffee",
        rows: &[],
        new_key: Some(key),
        notice: None,
        name: "",
    };
    let html = keys_page(ORIGIN, 200, &state).body;
    assert!(
        html.contains(&format!(
            "<button type=\"button\" class=\"code-copy key-copy\" data-copy-text=\"{key}\" aria-describedby=\"new-key-heading\">Copy</button>"
        )),
        "{html}"
    );
    assert!(html.contains(&format!(
        "id=\"new-key\" class=\"input input-square key-text\" readonly value=\"{key}\""
    )));
}
