//! The search results of PostgreSQL (`tests/golden/search.json`, written by
//! `scripts/golden/run.sh`) against this crate: ids, order, scores, totals.
//!
//! The test reads its own copy of the data that PostgreSQL searched
//! (`tests/golden/dictionary.json`, the 1,356 entries before ticket 18), so
//! it tests the algorithm against recorded results; new data does not change
//! it. PostgreSQL searched the headword, the English terms and the French
//! terms, not the synonym; since ticket 18 a synonym counts like the
//! headword, so the test reads the copy without its 33 synonyms: the text
//! that PostgreSQL searched.

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, Index, Order, SearchOptions};
use serde_json::Value;

const DICTIONARY: &str = include_str!("golden/dictionary.json");
const GOLDEN: &str = include_str!("golden/search.json");

fn index() -> Index {
    let mut dictionary = Dictionary::from_json(DICTIONARY).unwrap();
    for entry in &mut dictionary.entries {
        entry.synonym_kin = None;
    }
    Index::new(dictionary)
}

fn golden() -> Value {
    serde_json::from_str(GOLDEN).unwrap()
}

fn ids(values: &Value) -> Vec<u64> {
    values
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap())
        .collect()
}

#[test]
fn entries_and_domains_have_the_production_ids() {
    let index = index();
    let golden = golden();
    let domains: Vec<(u64, &str)> = index
        .domains()
        .iter()
        .map(|d| (d.id.into(), &*d.name))
        .collect();
    let want: Vec<(u64, &str)> = golden["domains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d[0].as_u64().unwrap(), d[1].as_str().unwrap()))
        .collect();
    assert_eq!(domains, want);
    assert_eq!(domains.len(), 19);

    let entries: Vec<(u64, &str, u64)> = index
        .entries()
        .map(|e| (e.id.into(), e.entry_id, e.domain_id.into()))
        .collect();
    let want: Vec<(u64, &str, u64)> = golden["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e[0].as_u64().unwrap(),
                e[1].as_str().unwrap(),
                e[2].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(entries, want);
    assert_eq!(entries.len(), 1356);
}

#[test]
fn all_headwords_are_in_the_database_order() {
    let index = index();
    let mut order = Vec::new();
    for page in 1.. {
        let options = SearchOptions {
            page: Some(page),
            limit: Some(100),
            ..SearchOptions::new(Order::Similarity)
        };
        let result = index.search("", &options);
        if result.hits.is_empty() {
            break;
        }
        order.extend(result.hits.iter().map(|h| u64::from(h.entry.id)));
    }
    assert_eq!(order, ids(&golden()["headword_order"]));
}

#[test]
fn every_case_gives_the_postgres_result() {
    every_case_matches(&index());
}

/// The index that the Worker reads from D1 gives the same results.
#[test]
fn every_case_gives_the_postgres_result_from_the_stored_form() {
    every_case_matches(&Index::from_stored(index().to_stored()).unwrap());
}

fn every_case_matches(index: &Index) {
    let golden = golden();
    let cases = golden["cases"].as_array().unwrap();
    assert!(cases.len() >= 300, "{} cases", cases.len());
    let mut failures = Vec::new();
    for case in cases {
        let options = SearchOptions {
            domain: case["domain"].as_str(),
            letter: case["letter"].as_str(),
            page: case["page"].as_i64(),
            limit: case["limit"].as_i64(),
            order: Order::Similarity,
        };
        let result = index.search(case["q"].as_str().unwrap(), &options);
        let got_ids: Vec<u64> = result.hits.iter().map(|h| u64::from(h.entry.id)).collect();
        let got_scores: Option<Vec<f64>> = result.hits.iter().map(|h| h.score).collect();
        let want_scores: Option<Vec<f64>> = case["scores"]
            .as_array()
            .map(|s| s.iter().map(|v| v.as_f64().unwrap()).collect());
        let same = result.total as u64 == case["total"].as_u64().unwrap()
            && result.page == case["page_used"].as_u64().unwrap()
            && u64::from(result.limit) == case["limit_used"].as_u64().unwrap()
            && got_ids == ids(&case["ids"])
            && (want_scores.is_none() && result.hits.iter().all(|h| h.score.is_none())
                || got_scores == want_scores && want_scores.is_some());
        if !same {
            failures.push(format!(
                "{case}\n  got total {} ids {got_ids:?} scores {got_scores:?}",
                result.total
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        cases.len(),
        failures
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
