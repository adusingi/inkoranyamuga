//! The Entry ID on the entry page: the first fact row with the exact id,
//! escaped, and a copy button that the CSS hides without script; below
//! the facts, one link to the correction page of the entry.

use std::rc::Rc;

use ink_core::{Dictionary, Index};
use ink_worker::pages::{self, PageRequest};

const ORIGIN: &str = "https://ink.test";

fn index_of(json: &str) -> Rc<Index> {
    Rc::new(Index::new(
        Dictionary::from_json(json).unwrap_or_else(|e| panic!("{e}")),
    ))
}

/// The body of `/entry/{encoded}` with the entries of `json`.
fn entry_page(json: &str, encoded: &str) -> String {
    let path = format!("/entry/{encoded}");
    let page = pages::route("GET", &path, "").unwrap_or_else(|| panic!("{path}"));
    let req = PageRequest {
        method: "GET",
        path: &path,
        query: "",
        origin: ORIGIN,
    };
    let reply = pages::render(&page, &req, Some(&index_of(json)));
    assert_eq!(reply.status, 200, "{path}");
    reply.body
}

const FULL: &str = r#"[{"entry_id":"rcha-it-000001","headword_kin":"Mudasobwa",
    "english_terms":["computer"],"french_terms":["ordinateur"],"synonym_kin":"orodinateri",
    "domain":"Hardware","definition_kin":"Igikoresho.","source_page":3}]"#;

#[test]
fn the_entry_id_is_the_first_fact_with_the_exact_id() {
    let html = entry_page(FULL, "rcha-it-000001");
    let facts = html
        .split_once("<dl class=\"entry-facts\">")
        .map(|(_, rest)| rest.trim_start())
        .unwrap_or_else(|| panic!("no facts"));
    assert!(
        facts.starts_with("<div class=\"fact fact-id\"><dt>Entry ID</dt>"),
        "{facts}"
    );
    assert!(
        html.contains("<span class=\"entry-id\" id=\"entry-id-value\">rcha-it-000001</span>"),
        "the id is shown as text"
    );
    assert!(html.find("Entry ID") < html.find("<dt>English</dt>"));
    assert_eq!(html.matches("<dt>Entry ID</dt>").count(), 1);
}

#[test]
fn the_copy_button_copies_the_id_and_names_what_it_copies() {
    let html = entry_page(FULL, "rcha-it-000001");
    let button = html
        .split_once("<button type=\"button\" class=\"code-copy entry-copy\"")
        .and_then(|(_, rest)| rest.split_once("</button>"))
        .map(|(button, _)| button)
        .unwrap_or_else(|| panic!("no copy button"));
    for part in [
        "data-copy-text=\"rcha-it-000001\"",
        "data-copy-done=\"Copied\"",
        "data-copy-status=\"entry-id-status\"",
        "data-copy-select=\"entry-id-value\"",
        "aria-label=\"Copy Entry ID\"",
        "<span data-copy-label>Copy</span>",
        "<svg",
    ] {
        assert!(button.contains(part), "{part} in {button}");
    }
    assert!(
        html.contains(
            "<span class=\"visually-hidden\" id=\"entry-id-status\" role=\"status\"></span>"
        ),
        "a live region for the result"
    );
}

#[test]
fn the_button_is_hidden_without_script() {
    // `code-copy` is the class that code.css hides when html has no `js`.
    let css = include_str!("../public/assets/css/code.css");
    assert!(css.contains("html:not(.js) .code-copy"));
}

#[test]
fn the_entry_id_is_escaped() {
    let json = r#"[{"entry_id":"a\"><b>x</b>&'","headword_kin":"H","english_terms":[],
        "french_terms":[],"domain":"D","definition_kin":"D"}]"#;
    let html = entry_page(json, "a%22%3E%3Cb%3Ex%3C%2Fb%3E%26'");
    assert!(!html.contains("<b>x</b>"), "no raw markup");
    assert!(!html.contains("\"><b>"), "no raw quote");
    let shown = html
        .split_once("id=\"entry-id-value\">")
        .and_then(|(_, rest)| rest.split_once("</span>"))
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("no id"));
    assert!(!shown.contains('<') && !shown.contains('"'), "{shown}");
    assert!(html.contains("data-copy-text=\"a&#34;&#62;&#60;b&#62;x&#60;/b&#62;&#38;&#39;\""));
}

#[test]
fn one_link_below_the_facts_opens_the_correction_page() {
    let html = entry_page(FULL, "rcha-it-000001");
    let link = "<a href=\"/entry/rcha-it-000001/suggest\" class=\"button-outline suggest-link\">Suggest a correction</a>";
    assert_eq!(html.matches(link).count(), 1, "{html}");
    let facts_end = html.find("</dl>").unwrap_or(usize::MAX);
    let at = html.find(link).unwrap_or(0);
    assert!(facts_end < at, "directly below the facts");
    assert_eq!(html[facts_end + 5..at].trim(), "", "nothing between");
    assert_eq!(html.matches("/suggest").count(), 1, "one link, no form");
    // A strange id is percent-encoded in the address and escaped.
    let json = r#"[{"entry_id":"a b?c","headword_kin":"x","english_terms":[],"french_terms":[],"domain":"D","definition_kin":"y"}]"#;
    let html = entry_page(json, "a%20b%3Fc");
    assert!(html.contains("href=\"/entry/a%20b%3Fc/suggest\""), "{html}");
}

#[test]
fn the_entry_page_keeps_its_cache_rules() {
    let path = "/entry/rcha-it-000001";
    let page = pages::route("GET", path, "").unwrap_or_else(|| panic!("{path}"));
    let req = PageRequest {
        method: "GET",
        path,
        query: "",
        origin: ORIGIN,
    };
    let reply = pages::render(&page, &req, Some(&index_of(FULL)));
    let cache = reply.headers.iter().find(|(n, _)| *n == "cache-control");
    assert_eq!(cache, Some(&("cache-control", "public, max-age=300")));
    assert!(!reply.headers.iter().any(|(n, _)| *n == "x-robots-tag"));
}
