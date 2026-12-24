//! The five headwords that the book prints with fill dashes (ticket 21):
//! the data has them without the dashes, and a search for the text of the
//! book, copied with its dashes, still finds the entry first. The trigrams
//! of PostgreSQL read a dash as a space, so both texts have the same ones;
//! `suggest` reads the prefix with the rule of the pipeline.

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, Index, Order, SearchOptions};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

/// The Entry ID, the headword and the text of the book.
const FILL_DASHES: [(&str, &str, &str); 5] = [
    (
        "rcha-it-000120",
        "Ibiro koranabuhanga",
        "Ibiro—koranabuhanga--",
    ),
    (
        "rcha-it-001010",
        "Musomambikamakuru ruziga",
        "Musomambikamakuru---ruziga",
    ),
    (
        "rcha-it-001406",
        "Ihuzamiraba mbonezamunyaruko",
        "Ihuzamiraba---mbonezamunyaruko------",
    ),
    (
        "rcha-it-001407",
        "Ihuzamiyoboro y’itumanaho",
        "Ihuzamiyoboro---y’itumanaho",
    ),
    (
        "rcha-it-001604",
        "Ururimi nyubakankoranabuhanga",
        "Ururimi----nyubakankoranabuhanga----",
    ),
];

fn first(index: &Index, q: &str, order: Order) -> String {
    let hits = index.search(q, &SearchOptions::new(order)).hits;
    hits.first()
        .map(|h| h.entry.entry_id.to_string())
        .unwrap_or_default()
}

#[test]
fn the_headwords_have_no_fill_dashes() {
    let dictionary = Dictionary::from_json(DICTIONARY).unwrap();
    for (id, head, _) in FILL_DASHES {
        let e = dictionary
            .entries
            .iter()
            .find(|e| e.entry_id == id)
            .unwrap();
        assert_eq!(e.headword_kin, head);
    }
}

#[test]
fn the_text_of_the_book_finds_the_entry_first() {
    let index = Index::new(Dictionary::from_json(DICTIONARY).unwrap());
    for (id, head, book) in FILL_DASHES {
        for q in [head, book] {
            assert_eq!(first(&index, q, Order::ExactFirst), id, "{q}");
            assert_eq!(first(&index, q, Order::Similarity), id, "legacy {q}");
            let suggested = index.suggest(q, 20);
            assert_eq!(
                suggested.first().map(|s| s.entry.entry_id),
                Some(id),
                "suggest {q}"
            );
        }
    }
}
