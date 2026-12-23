//! Loading rules of `scripts/seed.ts` and `translate`.

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, Index};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");
/// The data before ticket 18 (1,356 entries), which the golden test keeps.
const OLD: &str = include_str!("golden/dictionary.json");

fn entry(id: &str, headword: &str, english: &[&str], domain: &str) -> serde_json::Value {
    serde_json::json!({
        "entry_id": id, "headword_kin": headword, "pronunciation_kin": "",
        "synonym_kin": "s", "english_terms": english, "french_terms": [],
        "domain": domain, "definition_kin": "d", "source_page": 3, "source_year": 2026
    })
}

#[test]
fn repeated_entry_id_keeps_the_first_and_skips_a_number() {
    let json = serde_json::json!([
        entry("x-1", "B", &["one"], "Isakazamakuru."),
        entry("x-1", "C", &["two"], "Isakazamakuru."),
        entry("x-2", "A", &["three"], "Ubwenge bukorano."),
    ]);
    let dict = Dictionary::from_json(&json.to_string()).unwrap();
    let ids: Vec<(u32, &str)> = dict
        .entries
        .iter()
        .map(|e| (e.id, &*e.headword_kin))
        .collect();
    assert_eq!(ids, [(1, "B"), (3, "A")]);
    let names: Vec<&str> = dict.domains.iter().map(|d| &*d.name).collect();
    assert_eq!(names, ["Isakazamakuru", "Ubwenge bukorano"]);
    assert_eq!(dict.entries[1].domain_id, 2);
    assert_eq!(dict.domain(2).unwrap().name, "Ubwenge bukorano");
}

#[test]
fn empty_strings_become_none() {
    let json = serde_json::json!([entry("x-1", "B", &["one"], "Isakazamakuru.")]);
    let dict = Dictionary::from_json(&json.to_string()).unwrap();
    let e = &dict.entries[0];
    assert_eq!(e.pronunciation, None);
    assert_eq!(e.synonym_kin.as_deref(), Some("s"));
    assert_eq!((e.source_page, e.source_year), (Some(3), Some(2026)));
}

#[test]
fn bad_json_is_an_error() {
    let err = Dictionary::from_json("[{\"entry_id\": 1}]").unwrap_err();
    assert!(err.to_string().starts_with("invalid dictionary JSON"));
}

#[test]
fn the_dictionary_has_44_raw_domains_and_19_names() {
    let raw: Vec<serde_json::Value> = serde_json::from_str(DICTIONARY).unwrap();
    let mut distinct: Vec<&str> = raw.iter().map(|e| e["domain"].as_str().unwrap()).collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), 44);
    let dict = Dictionary::from_json(DICTIONARY).unwrap();
    assert_eq!(dict.domains.len(), 19);
    assert_eq!(dict.domains[4].name, "Ikoranabuhanga rya mudasobwa");
}

/// Entry IDs and domain ids are public addresses: each entry of the old data
/// is the same entry of the book (its definition and page), with the same
/// row id and domain; the 19 domains keep their ids. One old entry mixed the
/// fields of two entries of the book, so its domain changed.
#[test]
fn the_old_entry_ids_and_domain_ids_give_the_same_entry_and_domain() {
    let old = Dictionary::from_json(OLD).unwrap();
    let new = Dictionary::from_json(DICTIONARY).unwrap();
    assert_eq!(old.entries.len(), 1356);
    assert_eq!(new.domains, old.domains);
    let mut domain_changed = Vec::new();
    for (before, now) in old.entries.iter().zip(&new.entries) {
        assert_eq!(now.entry_id, before.entry_id);
        assert_eq!(now.id, before.id, "{}", now.entry_id);
        assert_eq!(
            now.definition_kin, before.definition_kin,
            "{}",
            now.entry_id
        );
        assert_eq!(now.source_page, before.source_page, "{}", now.entry_id);
        if now.domain_id != before.domain_id {
            domain_changed.push(now.entry_id.as_str());
        }
    }
    assert_eq!(domain_changed, ["rcha-it-000038"]);
    // The new entries follow, in the order of the book.
    let pages: Vec<_> = new.entries[1356..].iter().map(|e| e.source_page).collect();
    assert!(pages.windows(2).all(|w| w[0] <= w[1]));
    for (place, e) in (1u32..).zip(&new.entries) {
        assert_eq!(e.id, place);
        assert_eq!(e.entry_id, format!("rcha-it-{place:06}"));
    }
}

#[test]
fn translate_returns_every_entry_of_a_term_once() {
    let dict = Dictionary::from_json(DICTIONARY).unwrap();
    let index = Index::new(dict.clone());

    // English terms of more than one entry, case and space ignored.
    let mut keys: Vec<(String, u32)> = dict
        .entries
        .iter()
        .flat_map(|e| {
            e.english_terms
                .iter()
                .map(|t| (t.trim().to_lowercase(), e.id))
        })
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let mut shared = 0;
    for (i, (key, _)) in keys.iter().enumerate() {
        let first = i == 0 || keys[i - 1].0 != *key;
        let count = keys.iter().filter(|(k, _)| k == key).count();
        if first && count > 1 {
            shared += 1;
            let found = index.translate(&format!("  {} ", key.to_uppercase()));
            // The same word can also be a French term of another entry.
            let both = dict
                .entries
                .iter()
                .filter(|e| {
                    e.english_terms
                        .iter()
                        .chain(&e.french_terms)
                        .any(|t| t.trim().to_lowercase() == *key)
                })
                .count();
            assert!(both >= count);
            assert_eq!(found.len(), both, "{key}");
        }
    }
    assert_eq!(shared, 70);

    // "Computability Theory" is twice in one entry: it comes back once.
    let found = index.translate("computability theory");
    assert_eq!(found.len(), 1);

    let found = index.translate("Computer");
    assert!(!found.is_empty());
    assert!(
        found
            .windows(2)
            .all(|w| w[0].headword_kin <= w[1].headword_kin)
    );
    let has = |e: &ink_core::Entry| {
        e.english_terms
            .iter()
            .chain(&e.french_terms)
            .any(|t| t.trim().to_lowercase() == "computer")
    };
    assert!(found.iter().all(|e| has(&e.to_entry())));
    assert_eq!(found.len(), dict.entries.iter().filter(|e| has(e)).count());

    // French works too, and a part of a term does not match.
    let french = &dict.entries[0].french_terms[0];
    assert!(index.translate(french).iter().any(|e| e.id == 1));
    assert!(index.translate("comput").is_empty());
    assert!(index.translate("").is_empty());
}

/// The quote characters that `translate` treats as one: the ASCII
/// apostrophe and the forms that `normalizeQuotes` of `scripts/seed.ts`
/// replaces.
const QUOTES: [char; 7] = ['\'', '‘', '’', '‚', '‛', '`', '´'];

#[test]
fn translate_treats_quotes_and_runs_of_space_as_equal() {
    let dict = Dictionary::from_json(DICTIONARY).unwrap();
    let index = Index::new(dict.clone());
    let mut quoted = 0;
    for e in &dict.entries {
        for term in e.english_terms.iter().chain(&e.french_terms) {
            if !term.contains(QUOTES) {
                continue;
            }
            quoted += 1;
            for q in QUOTES {
                let query = term.replace(QUOTES, &q.to_string()).replace(' ', " \t ");
                let found = index.translate(&query);
                assert!(found.iter().any(|f| f.id == e.id), "{query}");
            }
        }
    }
    // Both quote forms occur in the data.
    assert_eq!(quoted, 232);

    let json = serde_json::json!([
        entry("x-1", "A", &["Computer's  memory"], "Isakazamakuru."),
        entry("x-2", "B", &["Computers memory"], "Isakazamakuru."),
    ]);
    let index = Index::new(Dictionary::from_json(&json.to_string()).unwrap());
    let ids = |q: &str| index.translate(q).iter().map(|e| e.id).collect::<Vec<_>>();
    assert_eq!(ids("computer’s memory"), [1]);
    assert_eq!(ids(" COMPUTER`S\n\u{A0}MEMORY "), [1]);
    assert_eq!(ids("computers memory"), [2]);
    assert!(ids("computer s memory").is_empty());
}
