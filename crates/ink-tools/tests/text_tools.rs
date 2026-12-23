//! The three tools that work on a text (ticket 14): their answers, and the
//! limits that the tools check (the schemas only describe them).
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod common;

use common::{call, index};
use ink_tools::{Glossary, Limits, MAX_LONG_TEXT, MAX_TERMS};
use serde_json::{Value, json};

fn anonymous() -> Glossary {
    Glossary::new(Some(index()), Limits::ANONYMOUS)
}

fn message(name: &str, input: Value) -> String {
    let tool = ink_tools::REGISTRY.tool(name).unwrap();
    let error = common::block_on(tool.call(&anonymous(), input)).unwrap_err();
    assert_eq!((error.status(), error.code), (400, "invalid_request"));
    error.message
}

#[test]
fn find_terms_gives_the_term_its_entries_and_the_words_of_the_text() {
    let text = "Enter your passwords to open the file.";
    let answer = call(&anonymous(), "find_terms", json!({ "text": text })).unwrap();
    assert_eq!(answer["total"], 2);
    let first = &answer["terms"][0];
    assert_eq!(first["found"], json!(["passwords"]));
    assert_eq!(first["term"], "Password");
    assert_eq!(first["languages"], json!(["english"]));
    assert_eq!(
        (first["count"].clone(), first["plural"].clone()),
        (json!(1), json!(true))
    );
    assert_eq!(first["entries"][0]["headword_kin"], "Ijambo banga");
    assert!(
        first["entries"][0]["definition_kin"]
            .as_str()
            .unwrap()
            .len()
            > 20
    );
    assert!(answer.get("note").is_none());
    let none = call(&anonymous(), "find_terms", json!({ "text": "xyzzy plugh" })).unwrap();
    assert_eq!(
        (none["total"].clone(), none["terms"].clone()),
        (json!(0), json!([]))
    );
    assert!(none["note"].as_str().unwrap().contains("Do not invent"));
}

/// The ticket 18 example: "data" is "amakuru" in the book, with the synonym
/// "imbonwa"; both count as used.
#[test]
fn check_translation_counts_the_headword_and_the_synonym() {
    for (word, used_as) in [("amakuru", "amakuru"), ("imbonwa", "imbonwa")] {
        let input = json!({ "source": "data", "translation": format!("Twakiriye {word}.") });
        let answer = call(&anonymous(), "check_translation", input).unwrap();
        let data = &answer["terms"][0];
        assert_eq!(data["status"], "used", "{word}");
        assert_eq!(data["used_as"], used_as, "{word}");
        assert!(
            data["headwords"]
                .as_array()
                .unwrap()
                .contains(&json!("Amakuru"))
        );
    }
}

#[test]
fn check_translation_says_used_or_not_found_and_explains_not_found() {
    let input = json!({
        "source": "Enter your password to open the file.",
        "translation": "Andika ijambo banga kugira ngo ufungure dosiye.",
    });
    let answer = call(&anonymous(), "check_translation", input).unwrap();
    let status: Vec<(&str, &str)> = answer["terms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["term"].as_str().unwrap(), t["status"].as_str().unwrap()))
        .collect();
    assert_eq!(status, [("Password", "used"), ("File", "not_found")]);
    assert_eq!(answer["terms"][0]["used_as"], "ijambo banga");
    // The headword of the book, then its synonym.
    assert_eq!(
        answer["terms"][1]["headwords"],
        json!(["Ifishiye", "Ifayiro"])
    );
    assert_eq!(
        (answer["used"].clone(), answer["not_found"].clone()),
        (json!(1), json!(1))
    );
    assert!(answer["note"].as_str().unwrap().contains("does not mean"));
}

#[test]
fn suggest_terms_gives_short_suggestions_in_order() {
    let answer = call(&anonymous(), "suggest_terms", json!({ "prefix": "pass" })).unwrap();
    assert_eq!(answer["limit"], 10);
    let second = &answer["suggestions"][1];
    assert_eq!(
        (
            &second["term"],
            &second["language"],
            &second["headword_kin"]
        ),
        (
            &json!("Password"),
            &json!("english"),
            &json!("Ijambo banga")
        )
    );
    assert_eq!(second["entry_id"], "rcha-it-000286");
    let few = call(
        &anonymous(),
        "suggest_terms",
        json!({ "prefix": "co", "limit": 50 }),
    )
    .unwrap();
    assert_eq!(few["suggestions"].as_array().unwrap().len(), 10);
    let none = call(&anonymous(), "suggest_terms", json!({ "prefix": "zzzz" })).unwrap();
    assert_eq!(none["suggestions"], json!([]));
}

#[test]
fn a_field_over_its_limit_is_named_with_the_limit() {
    let long = "a".repeat(MAX_LONG_TEXT + 1);
    let fits = "a ".repeat(MAX_LONG_TEXT / 2);
    assert_eq!(
        message("find_terms", json!({ "text": long })),
        "text is longer than 2000 characters"
    );
    assert!(call(&anonymous(), "find_terms", json!({ "text": fits })).is_ok());
    for (field, other) in [("source", "translation"), ("translation", "source")] {
        let input = json!({ field: long, other: "x" });
        assert_eq!(
            message("check_translation", input),
            format!("{field} is longer than 2000 characters")
        );
    }
    assert_eq!(
        message("find_terms", json!({ "text": " " })),
        "text is empty"
    );
    assert_eq!(
        message(
            "check_translation",
            json!({ "source": "file", "translation": "" })
        ),
        "translation is empty"
    );
    assert_eq!(
        message("suggest_terms", json!({ "prefix": " p " })),
        "prefix must have at least 2 characters"
    );
    assert_eq!(
        message("suggest_terms", json!({ "prefix": "p".repeat(201) })),
        "prefix is longer than 200 characters"
    );
}

#[test]
fn more_than_50_terms_are_cut_and_the_answer_says_so() {
    let index = index();
    let mut words: Vec<String> = index
        .entries()
        .filter_map(|e| e.english_terms.get(0))
        .filter(|t| t.chars().all(char::is_alphabetic) && t.len() > 3)
        .map(str::to_lowercase)
        .collect();
    words.sort();
    words.dedup();
    let text = words[..70].join(", ");
    assert!(text.chars().count() <= MAX_LONG_TEXT);
    let answer = call(&anonymous(), "find_terms", json!({ "text": text })).unwrap();
    assert!(answer["total"].as_u64().unwrap() > MAX_TERMS as u64);
    assert_eq!(answer["terms"].as_array().unwrap().len(), MAX_TERMS);
    assert!(answer["note"].as_str().unwrap().contains("first 50"));
    let input = json!({ "source": text, "translation": "nta jambo" });
    let checked = call(&anonymous(), "check_translation", input).unwrap();
    assert_eq!(checked["terms"].as_array().unwrap().len(), MAX_TERMS);
    assert_eq!(checked["not_found"], checked["total"]);
}
