//! `find_terms`, `check_translation` and `suggest` on the committed
//! dictionary (ticket 14).

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, Found, Index, Language};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

fn index() -> Index {
    Index::new(Dictionary::from_json(DICTIONARY).unwrap())
}

/// `(forms, term, count, plural)` of each term found.
fn found(index: &Index, text: &str) -> Vec<(Vec<String>, String, usize, bool)> {
    let row = |f: Found<'_, '_>| {
        let forms = f.forms.iter().map(|s| (*s).to_owned()).collect();
        (forms, f.term.to_owned(), f.count, f.plural)
    };
    index.find_terms(text).into_iter().map(row).collect()
}

fn terms(index: &Index, text: &str) -> Vec<String> {
    found(index, text).into_iter().map(|f| f.1).collect()
}

#[test]
fn the_terms_of_a_sentence_in_its_order() {
    let index = index();
    let all = index.find_terms("Enter your password to open the file.");
    let names: Vec<&str> = all.iter().map(|f| f.term).collect();
    assert_eq!(names, ["Password", "File"]);
    assert_eq!(all[0].entries[0].headword_kin, "Ijambo banga");
    assert_eq!(all[0].languages, [Language::English]);
}

#[test]
fn the_longest_term_wins_and_only_whole_words_count() {
    let index = index();
    assert_eq!(
        terms(&index, "Change the default password."),
        ["Default password"]
    );
    assert!(
        terms(&index, "business").is_empty(),
        "Bus is not in business"
    );
    assert_eq!(terms(&index, "a bus"), ["Bus"]);
    assert!(terms(&index, "e-mailing W3C").is_empty());
}

#[test]
fn a_plural_of_the_last_word_matches_and_says_so() {
    let index = index();
    let rows = found(
        &index,
        "Two passwords, the default passwords, files and NICs",
    );
    let plural: Vec<(&str, bool)> = rows.iter().map(|r| (r.1.as_str(), r.3)).collect();
    assert_eq!(
        plural,
        [
            ("Password", true),
            ("Default password", true),
            ("File", true),
            ("NIC", true)
        ]
    );
    // "its" is not a plural of "IT": the stem is too short and in small letters.
    assert!(!terms(&index, "its").iter().any(|t| t == "IT"));
}

#[test]
fn a_term_twice_is_one_result_with_a_count() {
    let index = index();
    let rows = found(&index, "Password, PASSWORD and passwords.");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, ["Password", "PASSWORD", "passwords"]);
    assert_eq!((rows[0].2, rows[0].3), (3, true));
}

#[test]
fn french_apostrophes_accents_hyphens_and_signs() {
    let index = index();
    for text in [
        "Le carnet d'adresses",
        "Le carnet d’adresses",
        "le carnet  D‘ADRESSES",
    ] {
        assert_eq!(terms(&index, text), ["Carnet d'adresses"], "{text}");
    }
    // An accent as a letter and a combining accent are the same.
    assert_eq!(terms(&index, "Les donne\u{301}es"), ["Données"]);
    assert_eq!(terms(&index, "Les DONNÉES"), ["Données"]);
    // The dictionary writes "Pare- feu"; a text writes "pare-feu".
    for text in ["le pare-feu", "le Pare- feu", "le pare‑feu"] {
        assert_eq!(terms(&index, text), ["Pare- feu"], "{text}");
    }
    assert_eq!(terms(&index, "C++ and 2.0, then W3."), ["C++", "2.0", "W3"]);
    let french = index.find_terms("l'ordinateur");
    assert_eq!(french[0].languages, [Language::French]);
}

#[test]
fn an_empty_text_or_a_text_without_a_term_finds_nothing() {
    let index = index();
    for text in ["", "   ", "xyzzy plugh", "Ijambo banga"] {
        assert!(index.find_terms(text).is_empty(), "{text:?}");
    }
}

#[test]
fn a_translation_has_a_headword_or_a_synonym_as_whole_words() {
    let index = index();
    let check = |source: &str, translation: &str| -> Vec<(String, Option<String>)> {
        index
            .check_translation(source, translation)
            .into_iter()
            .map(|c| (c.found.term.to_owned(), c.used.map(str::to_owned)))
            .collect()
    };
    let rows = check(
        "Enter your password to open the file.",
        "Andika IJAMBO  banga kugira ngo ufungure dosiye.",
    );
    assert_eq!(
        rows,
        [
            ("Password".to_owned(), Some("IJAMBO  banga".to_owned())),
            ("File".to_owned(), None)
        ]
    );
    // "Incapisho" is a synonym of "Buto yo gucapa" (print button).
    let rows = check("Click the print button", "Kanda kuri incapisho.");
    assert_eq!(
        rows[1],
        ("Print button".to_owned(), Some("incapisho".to_owned()))
    );
    // A headword inside another word does not count.
    let rows = check("Install the package", "Shyiraho mapaki");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].1, None);
    let all = index.check_translation("Click the print button", "x");
    assert_eq!(
        all[1].headwords,
        ["Buto yo gucapa", "Incapisho", "buto yo gusohora"]
    );
}

#[test]
fn suggestions_the_exact_term_then_starts_then_later_words() {
    let index = index();
    let list = |prefix: &str| -> Vec<&str> {
        let all = index.suggest(prefix, 10);
        all.into_iter().map(|s| s.term).collect::<Vec<_>>()
    };
    let pass = list("pass");
    assert_eq!(pass[..2], ["pass", "Password"]);
    assert!(pass.contains(&"Mot de passe"), "a later word: {pass:?}");
    assert_eq!(list("IJAMBO")[0], "Ijambo banga");
    assert_eq!(list("pare-f")[0], "Pare- feu");
    assert!(list("zzzz").is_empty());
    assert_eq!(index.suggest("co", 3).len(), 3);
    let first = &index.suggest("password", 1)[0];
    assert_eq!(
        (first.language, first.entry.headword_kin),
        (Language::English, "Ijambo banga")
    );
}

/// Every term of the dictionary (ticket 14, "Done when"): `find_terms`
/// finds each English and French term in a sentence, and each term, in
/// the three languages, is the first suggestion for its full text.
#[test]
fn every_term_is_found_and_is_its_own_first_suggestion() {
    let index = index();
    // The key of a text: case, white space, the quote form and the space
    // after a hyphen do not count.
    let key = |s: &str| {
        let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
        s.to_lowercase().replace('\'', "’").replace("- ", "-")
    };
    let mut missed = Vec::new();
    for e in index.entries() {
        for term in e.english_terms.iter().chain(e.french_terms.iter()) {
            // The book gives one French term in brackets alone, "(DSP)": a
            // term starts with a word, so a text never has it.
            if term.starts_with('(') {
                continue;
            }
            let text = format!("We read {term} here.");
            let hit = index
                .find_terms(&text)
                .iter()
                .any(|f| f.entries.iter().any(|x| x.id == e.id));
            if !hit {
                missed.push(format!("find {term:?}"));
            }
        }
        let kinyarwanda = std::iter::once(e.headword_kin);
        for term in e
            .english_terms
            .iter()
            .chain(e.french_terms.iter())
            .chain(kinyarwanda)
        {
            if term.trim().chars().count() < 2 {
                continue;
            }
            let first = index.suggest(term, 1);
            let ok = first.first().is_some_and(|s| key(s.term) == key(term));
            if !ok {
                missed.push(format!(
                    "suggest {term:?}: {:?}",
                    first.first().map(|s| s.term)
                ));
            }
        }
    }
    assert!(missed.is_empty(), "{} missed: {missed:#?}", missed.len());
}
