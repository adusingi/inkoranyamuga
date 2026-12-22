//! The routes against answers of the live site (`tests/recorded/`, written
//! by `scripts/recorded/record.py`): status and body text, field order and
//! number format included.
//!
//! PostgreSQL returns rows with an equal headword and score in no fixed
//! order, so such rows are compared as a set: within each run of equal
//! headword and score, the rows of both sides are sorted before the texts
//! are compared.

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, Index};
use ink_worker::routes::{Request, respond};
use serde::Deserialize;
use serde_json::value::RawValue;

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");
const RECORDED: &str = include_str!("recorded/production.json");

#[derive(Deserialize)]
struct Recorded {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    path: String,
    status: u16,
    body: String,
    /// Today error 500; the Worker gives the default (map decision N3).
    changed: bool,
}

#[derive(Deserialize)]
struct Rows<'a> {
    #[serde(borrow)]
    data: Vec<&'a RawValue>,
}

/// The index as the Worker has it: read from the stored form.
fn index() -> Index {
    let built = Index::new(Dictionary::from_json(DICTIONARY).unwrap());
    Index::from_stored_json(&built.to_stored_json()).unwrap()
}

fn get(index: &Index, path: &str) -> (u16, String) {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let request = Request {
        method: "GET",
        path,
        query,
        ..Request::default()
    };
    let reply = respond(&request, Some(index));
    (reply.status, reply.body)
}

/// The body with the rows of each run of equal headword and score sorted.
fn canonical(text: &str) -> String {
    let Ok(rows) = serde_json::from_str::<Rows<'_>>(text) else {
        return text.to_owned();
    };
    let rows: Vec<&str> = rows.data.iter().map(|r| r.get()).collect();
    let prefix = format!("{{\"data\":[{}]", rows.join(","));
    assert!(text.starts_with(&prefix), "not compact JSON: {text}");
    let rest = &text[prefix.len()..];
    let key = |row: &str| {
        let v: serde_json::Value = serde_json::from_str(row).unwrap();
        (v["headword_kin"].to_string(), v["score"].to_string())
    };
    let mut sorted: Vec<&str> = Vec::with_capacity(rows.len());
    let mut start = 0;
    for i in 1..=rows.len() {
        if i == rows.len() || key(rows[i]) != key(rows[start]) {
            let mut run = rows[start..i].to_vec();
            run.sort_unstable();
            sorted.extend(run);
            start = i;
        }
    }
    format!("{{\"data\":[{}]{rest}", sorted.join(","))
}

#[test]
fn every_route_gives_the_recorded_production_answer() {
    let index = index();
    let recorded: Recorded = serde_json::from_str(RECORDED).unwrap();
    assert!(recorded.cases.len() >= 30);
    let mut same_order = 0;
    let mut compared = 0;
    for case in recorded.cases.iter().filter(|c| !c.changed) {
        let (status, body) = get(&index, &case.path);
        assert_eq!(status, case.status, "{}", case.path);
        assert_eq!(canonical(&body), canonical(&case.body), "{}", case.path);
        compared += 1;
        same_order += usize::from(body == case.body);
    }
    assert_eq!(compared, recorded.cases.len() - 2);
    // Most answers are equal byte for byte; the rest differ only in the
    // order of rows with an equal headword and score.
    assert!(same_order * 2 > compared, "{same_order} of {compared}");
}

#[test]
fn a_page_or_limit_that_is_not_a_number_gives_the_default() {
    let index = index();
    let recorded: Recorded = serde_json::from_str(RECORDED).unwrap();
    let changed: Vec<&Case> = recorded.cases.iter().filter(|c| c.changed).collect();
    assert_eq!(changed.len(), 2);
    let default = get(&index, "/api/internal/terms");
    for case in changed {
        assert_eq!(case.status, 500, "today: {}", case.path);
        assert_eq!(case.body, r#"{"error":"Search failed"}"#);
        assert_eq!(get(&index, &case.path), default, "{}", case.path);
    }
}
