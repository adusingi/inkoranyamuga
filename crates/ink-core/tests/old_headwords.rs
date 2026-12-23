//! Nobody loses a result (ticket 18): the headword that each of the 1,356
//! entries had before ticket 18 still finds its entry, in the first place.
//! When several entries have the query as a term, they all come first, so
//! "the first place" is the group of these entries at the top.

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, EntryView, Index, Order, SearchOptions};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");
/// The data before ticket 18.
const OLD: &str = include_str!("golden/dictionary.json");

/// Old headwords that were not a term of the book, but a fault of the old
/// parser: "G" (the book has "2G (2G)" … "5G"), and the end of a definition
/// before a headword. The entries keep their ID; their term finds them.
const NOT_A_TERM: [&str; 6] = [
    "rcha-it-000311",
    "rcha-it-000312",
    "rcha-it-000313",
    "rcha-it-000314",
    "rcha-it-000315",
    "rcha-it-001093",
];

fn key(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    text.to_lowercase().replace('\'', "’")
}

/// True when the entry has `q` as its headword, a synonym or a term.
fn has_term(e: &EntryView<'_>, q: &str) -> bool {
    let q = key(q);
    std::iter::once(e.headword_kin)
        .chain(e.synonyms())
        .chain(e.english_terms.iter())
        .chain(e.french_terms.iter())
        .any(|t| key(t) == q)
}

#[test]
fn every_old_headword_finds_its_entry_first() {
    let index = Index::new(Dictionary::from_json(DICTIONARY).unwrap());
    let old = Dictionary::from_json(OLD).unwrap();
    let mut lost = Vec::new();
    for e in old
        .entries
        .iter()
        .filter(|e| !NOT_A_TERM.contains(&&*e.entry_id))
    {
        let q = e.headword_kin.as_str();
        let options = SearchOptions {
            limit: Some(100),
            ..SearchOptions::new(Order::ExactFirst)
        };
        let hits = index.search(q, &options).hits;
        // The entries with the term, or the first entry when none has it.
        let group = hits
            .iter()
            .take_while(|h| has_term(&h.entry, q))
            .count()
            .max(1);
        let place = hits.iter().position(|h| h.entry.entry_id == e.entry_id);
        if !place.is_some_and(|p| p < group) {
            lost.push(format!(
                "{} {q:?} at {place:?}, first {:?}",
                e.entry_id,
                hits.first().map(|h| h.entry.headword_kin)
            ));
        }
        // The legacy order (PostgreSQL) has no exact group: the entry is a
        // result on the first page of 100.
        let options = SearchOptions {
            limit: Some(100),
            ..SearchOptions::new(Order::Similarity)
        };
        if !index
            .search(q, &options)
            .hits
            .iter()
            .any(|h| h.entry.entry_id == e.entry_id)
        {
            lost.push(format!("legacy {} {q:?}", e.entry_id));
        }
    }
    assert!(lost.is_empty(), "{} lost: {lost:#?}", lost.len());
}

#[test]
fn the_old_parser_faults_find_their_entry_by_the_term_of_the_book() {
    let index = Index::new(Dictionary::from_json(DICTIONARY).unwrap());
    for (q, id) in [
        ("2G", "rcha-it-000311"),
        ("5G", "rcha-it-000314"),
        ("Ubukungu bushingiye kuri murandasi", "rcha-it-001093"),
    ] {
        let hits = index.search(q, &SearchOptions::new(Order::ExactFirst)).hits;
        assert_eq!(hits[0].entry.entry_id, id, "{q}");
    }
}

#[test]
fn every_old_headword_suggests_its_entry() {
    let index = Index::new(Dictionary::from_json(DICTIONARY).unwrap());
    let old = Dictionary::from_json(OLD).unwrap();
    let lost: Vec<_> = old
        .entries
        .iter()
        .filter(|e| !NOT_A_TERM.contains(&&*e.entry_id))
        .filter(|e| {
            !index
                .suggest(&e.headword_kin, 20)
                .iter()
                .any(|s| s.entry.entry_id == e.entry_id)
        })
        .map(|e| format!("{} {:?}", e.entry_id, e.headword_kin))
        .collect();
    assert!(lost.is_empty(), "{} lost: {lost:#?}", lost.len());
}
