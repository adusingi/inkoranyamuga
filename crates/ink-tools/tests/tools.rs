//! The behaviour of the four tools of the glossary on the committed
//! dictionary; the three tools for texts are in `text_tools.rs`.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod common;

use common::{call, index};
use ink_tools::{Glossary, Limits};
use serde_json::json;

fn anonymous() -> Glossary {
    Glossary::new(Some(index()), Limits::ANONYMOUS)
}

fn with_key() -> Glossary {
    Glossary::new(Some(index()), Limits::KEY)
}

#[test]
fn search_ranks_by_similarity_in_any_of_the_three_languages() {
    for q in ["computer", "ordinateur", "mudasobwa"] {
        let page = call(&anonymous(), "search_terms", json!({ "q": q })).unwrap();
        assert_eq!(page["results"][0]["entry_id"], "rcha-it-000988", "{q}");
        assert!(page["results"][0]["score"].as_f64().unwrap() > 0.0);
    }
    let browse = call(&anonymous(), "search_terms", json!({ "letter": "m" })).unwrap();
    let first = browse["results"][0]["headword_kin"].as_str().unwrap();
    assert!(first.starts_with('M'), "{first}");
    assert!(browse["results"][0].get("score").is_none());
}

/// Ticket 11: the entry with exactly the term comes first, although its
/// score is lower than that of the next result.
#[test]
fn search_puts_the_exact_term_first() {
    let page = call(&anonymous(), "search_terms", json!({ "q": "Password" })).unwrap();
    let results = page["results"].as_array().unwrap();
    assert_eq!(results[0]["headword_kin"], "Ijambo banga");
    let score = |i: usize| results[i]["score"].as_f64().unwrap();
    assert!(score(0) < score(1), "{} {}", score(0), score(1));
}

#[test]
fn a_limit_above_the_maximum_of_the_caller_is_reduced_and_the_answer_says_so() {
    let cases = [
        (anonymous(), json!({}), 20, 20),
        (anonymous(), json!({ "limit": 50 }), 20, 20),
        (anonymous(), json!({ "limit": 7 }), 7, 20),
        (with_key(), json!({}), 20, 100),
        (with_key(), json!({ "limit": 100 }), 100, 100),
        (with_key(), json!({ "limit": 500 }), 100, 100),
        (with_key(), json!({ "limit": 0 }), 1, 100),
    ];
    for (backend, input, limit, max) in cases {
        let page = call(&backend, "search_terms", input.clone()).unwrap();
        assert_eq!(page["limit"], limit, "{input}");
        assert_eq!(page["max_limit"], max, "{input}");
        assert_eq!(page["results"].as_array().unwrap().len(), limit, "{input}");
        assert_eq!(page["total"], index().len(), "{input}");
    }
}

#[test]
fn pages_and_domains_filter_the_results() {
    let domain = "Ikoranabuhanga rya murandasi";
    let page = call(
        &anonymous(),
        "search_terms",
        json!({ "domain": domain, "page": 2, "limit": 5 }),
    )
    .unwrap();
    assert_eq!(page["page"], 2);
    for row in page["results"].as_array().unwrap() {
        assert_eq!(row["domain_name"], domain);
    }
    let none = call(&anonymous(), "search_terms", json!({ "domain": "nowhere" })).unwrap();
    assert_eq!(
        (none["total"].clone(), none["results"].clone()),
        (json!(0), json!([]))
    );
}

#[test]
fn search_refuses_input_that_it_cannot_use() {
    for input in [
        json!({ "letter": "ab" }),
        json!({ "letter": "é" }),
        json!({ "q": "x".repeat(201) }),
        json!({ "unknown": 1 }),
    ] {
        let refused = call(&anonymous(), "search_terms", input.clone());
        assert_eq!(refused.unwrap_err(), (400, "invalid_request"), "{input}");
    }
}

#[test]
fn get_term_reads_one_entry_and_names_a_missing_one() {
    let entry = call(&anonymous(), "get_term", json!({ "id": "rcha-it-000988" })).unwrap();
    assert_eq!(entry["headword_kin"], "Mudasobwa");
    assert_eq!(entry["english_terms"], json!(["Computer"]));
    assert_eq!(entry["french_terms"], json!(["Ordinateur"]));
    assert_eq!(entry["domain_name"], "Ikoranabuhanga rya mudasobwa");
    assert!(entry.get("score").is_none());
    let missing = call(&anonymous(), "get_term", json!({ "id": "rcha-it-999999" }));
    assert_eq!(missing.unwrap_err(), (404, "not_found"));
}

#[test]
fn list_domains_gives_every_domain_by_name() {
    let list = call(&anonymous(), "list_domains", json!({})).unwrap();
    let names: Vec<&str> = list["domains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(names.len(), index().domains().len());
    assert!(names.is_sorted());
    assert!(names.contains(&"Ikoranabuhanga rya mudasobwa"));
}

#[test]
fn translate_gives_every_entry_with_exactly_this_term() {
    let found = call(
        &anonymous(),
        "translate_term",
        json!({ "term": " COMPUTER " }),
    )
    .unwrap();
    assert_eq!(found["matches"][0]["headword_kin"], "Mudasobwa");
    assert!(found.get("note").is_none());
    // A term of several entries gives all of them, not only the first.
    let index = index();
    let shared = index
        .entries()
        .flat_map(|e| e.english_terms.iter().collect::<Vec<_>>())
        .find(|t| index.translate(t).len() > 1)
        .unwrap();
    let all = call(&anonymous(), "translate_term", json!({ "term": shared })).unwrap();
    let want = index.translate(shared).len();
    assert_eq!(all["matches"].as_array().unwrap().len(), want, "{shared}");
}

#[test]
fn translate_without_an_exact_match_says_so_and_guesses_nothing() {
    let none = call(&anonymous(), "translate_term", json!({ "term": "ordina" })).unwrap();
    assert_eq!(none["matches"], json!([]));
    let note = none["note"].as_str().unwrap();
    assert!(
        note.contains("No entry") && note.contains("search_terms"),
        "{note}"
    );
    for term in ["", "   ", &"x".repeat(201)] {
        let refused = call(&anonymous(), "translate_term", json!({ "term": term }));
        assert_eq!(refused.unwrap_err(), (400, "invalid_request"));
    }
}

#[test]
fn a_dictionary_that_did_not_load_is_an_internal_error() {
    let none = Glossary::new(None, Limits::ANONYMOUS);
    for (name, input) in [
        ("search_terms", json!({ "q": "x" })),
        ("get_term", json!({ "id": "x" })),
        ("list_domains", json!({})),
        ("translate_term", json!({ "term": "x" })),
        ("find_terms", json!({ "text": "x" })),
        (
            "check_translation",
            json!({ "source": "x", "translation": "x" }),
        ),
        ("suggest_terms", json!({ "prefix": "xy" })),
    ] {
        assert_eq!(
            call(&none, name, input).unwrap_err(),
            (500, "internal_error")
        );
    }
}
