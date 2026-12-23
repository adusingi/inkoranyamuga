//! [`Order::ExactFirst`]: the entries that have exactly the query as a term
//! come first; the other entries keep the order of [`Order::Similarity`].

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use std::collections::BTreeSet;

use ink_core::{Dictionary, EntryView, Index, Order, SearchOptions};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

fn index() -> Index {
    Index::new(Dictionary::from_json(DICTIONARY).unwrap())
}

/// The key of `translate`, written again only to check the results.
fn key(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(['\'', '‘', '‚', '‛', '`', '´'], "’")
}

/// True when the entry has `q` as its headword, one of its synonyms, or one
/// of its English or French terms.
fn is_exact(entry: &EntryView<'_>, q: &str) -> bool {
    let q = key(q);
    let mut terms = vec![entry.headword_kin];
    terms.extend(entry.synonyms());
    terms.extend(entry.english_terms.iter());
    terms.extend(entry.french_terms.iter());
    terms.iter().any(|t| key(t) == q)
}

/// All results of a query, page after page of 100, with their entries.
fn all<'a>(index: &'a Index, q: &str, order: Order, domain: Option<&str>) -> Vec<EntryView<'a>> {
    let mut out = Vec::new();
    for page in 1.. {
        let options = SearchOptions {
            domain,
            page: Some(page),
            limit: Some(100),
            ..SearchOptions::new(order)
        };
        let result = index.search(q, &options);
        if result.hits.is_empty() {
            break;
        }
        out.extend(result.hits.iter().map(|h| h.entry));
    }
    out
}

fn first<'a>(index: &'a Index, q: &str) -> EntryView<'a> {
    let page = index.search(q, &SearchOptions::new(Order::ExactFirst));
    page.hits[0].entry
}

#[test]
fn password_has_ijambo_banga_at_place_one() {
    let index = index();
    assert_eq!(first(&index, "password").headword_kin, "Ijambo banga");
    // The legacy order is that of PostgreSQL: not at place 1.
    let legacy = index.search("password", &SearchOptions::new(Order::Similarity));
    assert_ne!(legacy.hits[0].entry.headword_kin, "Ijambo banga");
}

/// Every English, French, headword and synonym term of the dictionary, as
/// a search in lower case, has an entry with exactly that term at place 1.
#[test]
fn every_term_of_the_dictionary_is_at_place_one() {
    let index = index();
    let mut terms = BTreeSet::new();
    for e in index.entries() {
        terms.insert(e.headword_kin.to_lowercase());
        terms.extend(e.synonyms().map(str::to_lowercase));
        terms.extend(e.english_terms.iter().map(str::to_lowercase));
        terms.extend(e.french_terms.iter().map(str::to_lowercase));
    }
    assert!(terms.len() > 4_500, "{} terms", terms.len());
    let missed: Vec<&String> = terms
        .iter()
        .filter(|q| !is_exact(&first(&index, q), q))
        .collect();
    assert!(
        missed.is_empty(),
        "{} missed: {:?}",
        missed.len(),
        &missed[..missed.len().min(10)]
    );
}

/// The query of each check, and the entries that are not exact keep the
/// order of the legacy search; no entry comes two times.
#[test]
fn the_other_entries_keep_their_order() {
    let index = index();
    for q in [
        "password",
        "data",
        "software",
        "link",
        "mot de passe",
        "logiciel",
        "computer",
    ] {
        let legacy = all(&index, q, Order::Similarity, None);
        let exact = all(&index, q, Order::ExactFirst, None);
        let split = exact.iter().take_while(|e| is_exact(e, q)).count();
        assert!(split > 0, "{q}: no exact entry");
        assert!(exact[split..].iter().all(|e| !is_exact(e, q)), "{q}");
        let rest: Vec<u32> = exact[split..].iter().map(|e| e.id).collect();
        let want: Vec<u32> = legacy
            .iter()
            .filter(|e| !is_exact(e, q))
            .map(|e| e.id)
            .collect();
        assert_eq!(rest, want, "{q}");
        let ids: BTreeSet<u32> = exact.iter().map(|e| e.id).collect();
        assert_eq!(ids.len(), exact.len(), "{q}: an entry comes two times");
        let total = index
            .search(q, &SearchOptions::new(Order::ExactFirst))
            .total;
        assert_eq!(total, exact.len(), "{q}");
    }
}

/// "link" is an English term of three entries: all three come first, by
/// score and then headword, and each page has its part.
#[test]
fn several_exact_entries_and_page_two() {
    let index = index();
    let found = index.translate("link");
    assert_eq!(found.len(), 3);
    let exact = all(&index, "link", Order::ExactFirst, None);
    let head: BTreeSet<u32> = exact[..3].iter().map(|e| e.id).collect();
    assert_eq!(head, found.iter().map(|e| e.id).collect());

    let page = |n| {
        let options = SearchOptions {
            page: Some(n),
            limit: Some(2),
            ..SearchOptions::new(Order::ExactFirst)
        };
        index.search("link", &options)
    };
    let (one, two) = (page(1), page(2));
    assert_eq!(one.total, exact.len());
    assert_eq!(two.total, exact.len());
    let ids: Vec<u32> = one
        .hits
        .iter()
        .chain(&two.hits)
        .map(|h| h.entry.id)
        .collect();
    assert_eq!(ids, exact[..4].iter().map(|e| e.id).collect::<Vec<_>>());
    let scores: Vec<f64> = one
        .hits
        .iter()
        .chain(&two.hits)
        .map(|h| h.score.unwrap())
        .collect();
    assert!(
        scores[0] >= scores[1] && scores[1] >= scores[2],
        "{scores:?}"
    );
}

#[test]
fn the_domain_filter_still_applies() {
    let index = index();
    let found = index.translate("link");
    for e in &found {
        let name = &index.domain(e.domain_id).unwrap().name;
        let list = all(&index, "link", Order::ExactFirst, Some(name));
        assert!(list.iter().all(|x| x.domain_id == e.domain_id));
        let want = found.iter().filter(|x| x.domain_id == e.domain_id).count();
        assert_eq!(
            list.iter().take_while(|x| is_exact(x, "link")).count(),
            want
        );
    }
    assert!(all(&index, "link", Order::ExactFirst, Some("no such domain")).is_empty());
}

#[test]
fn case_white_space_and_quotes_do_not_count() {
    let index = index();
    assert_eq!(first(&index, "  PASSWORD ").headword_kin, "Ijambo banga");
    let e = first(&index, "  MOT \t DE   passe ");
    assert!(
        e.french_terms.iter().any(|t| key(t) == "mot de passe"),
        "{e:?}"
    );
    let e = first(&index, "bouton d'alimentation");
    assert!(
        e.french_terms.iter().any(|t| t == "bouton d’alimentation"),
        "{e:?}"
    );
    let e = first(&index, "Bouton D`Alimentation");
    assert!(
        e.french_terms.iter().any(|t| t == "bouton d’alimentation"),
        "{e:?}"
    );
}

/// A small dictionary: one term without a trigram, and one entry whose
/// similarity is too low to be found, but has the query as a term.
const SMALL: &str = r#"[
  {"entry_id":"x-1","headword_kin":"Akamenyetso","english_terms":["&"],
   "french_terms":["Esperluette"],"domain":"D.","definition_kin":"…"},
  {"entry_id":"x-2","headword_kin":"Ijambo rirerire cyane kandi rifite amagambo menshi",
   "english_terms":["ab","the quick brown fox jumps over the lazy dog while seven tired zebras sleep"],
   "french_terms":["un très long texte français pour le test de cette recherche"],
   "domain":"D.","definition_kin":"…"},
  {"entry_id":"x-3","headword_kin":"Ab","english_terms":["Abc"],
   "french_terms":["Abc"],"domain":"D.","definition_kin":"…"}
]"#;

#[test]
fn a_query_without_a_trigram_finds_the_exact_term() {
    let index = Index::new(Dictionary::from_json(SMALL).unwrap());
    let legacy = index.search(" & ", &SearchOptions::new(Order::Similarity));
    assert_eq!(legacy.total, 0);
    let page = index.search(" & ", &SearchOptions::new(Order::ExactFirst));
    assert_eq!(page.total, 1);
    assert_eq!(page.hits[0].entry.entry_id, "x-1");
    assert_eq!(page.hits[0].score, Some(0.0));
    assert_eq!(
        index
            .search("?", &SearchOptions::new(Order::ExactFirst))
            .total,
        0
    );
}

#[test]
fn an_exact_entry_is_found_below_the_minimum_similarity() {
    let index = Index::new(Dictionary::from_json(SMALL).unwrap());
    let legacy: Vec<&str> = all(&index, "ab", Order::Similarity, None)
        .iter()
        .map(|e| e.entry_id)
        .collect();
    assert!(!legacy.contains(&"x-2"), "{legacy:?}");
    let exact: Vec<&str> = all(&index, "AB", Order::ExactFirst, None)
        .iter()
        .map(|e| e.entry_id)
        .collect();
    // Both have "ab": x-3 as headword (higher score), x-2 as English term.
    // x-1 is similar ("Akamenyetso"), not exact.
    assert_eq!(exact, ["x-3", "x-2", "x-1"]);
}
