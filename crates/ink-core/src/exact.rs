//! The exact test of [`crate::Order::ExactFirst`]: does an entry have the
//! query as its headword, synonym, English term or French term?
//!
//! A key comparison for each term of each entry would cost every search
//! about 5,000 comparisons. The trigram loop of the search makes this
//! cheap: a field that has the query as a term has every trigram of the
//! query (`ranked` in `search.rs` counts them anyway), so only such fields
//! are compared. Each synonym of an entry (see `synonym.rs`) is compared
//! alone, without its pronunciation, when one of the synonym sets of the
//! entry has every trigram of the query. A query without a trigram makes
//! every field a candidate.
//!
//! This holds because two texts with the same key also have the same
//! trigrams: the test `equal_keys_give_the_same_trigrams` checks it for
//! every character of the dictionary against all of Unicode.

use crate::index::{HEADWORD, Index, Record, TERMS};
use crate::translate::has_key;

/// The fields of an entry that have every trigram of the query.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Candidates {
    pub(crate) headword: bool,
    pub(crate) english: bool,
    pub(crate) french: bool,
    pub(crate) synonym: bool,
}

impl Index {
    /// True when the entry at position `i` has a term with the key `key`.
    /// Only the fields in `candidates` are compared.
    pub(crate) fn is_exact(&self, i: u32, r: &Record, key: &str, candidates: Candidates) -> bool {
        let is = |k: u32| has_key(self.string(k), key);
        let english = r.first + TERMS;
        let french = english + r.english;
        (candidates.headword && is(r.first + HEADWORD))
            || (candidates.synonym && self.has_synonym_key(i, key))
            || (candidates.english && (english..french).any(is))
            || (candidates.french && (french..french + r.french).any(is))
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "a test fails loudly on an unexpected error; that is the intent"
    )]

    use std::collections::{BTreeMap, BTreeSet};

    use crate::dictionary::Dictionary;
    use crate::pg_ctype::{is_word_char, to_lower};
    use crate::translate::{QUOTES, term_key};
    use crate::trigram::trigrams;

    const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

    /// Every character of the headwords, synonyms and terms.
    fn characters() -> BTreeSet<char> {
        let dictionary = Dictionary::from_json(DICTIONARY).unwrap();
        let mut out = BTreeSet::new();
        for e in &dictionary.entries {
            out.extend(e.headword_kin.chars());
            out.extend(e.synonym_kin.iter().flat_map(|s| s.chars()));
            out.extend(e.english_terms.iter().flat_map(|t| t.chars()));
            out.extend(e.french_terms.iter().flat_map(|t| t.chars()));
        }
        out
    }

    /// The key ignores case, white space and the quote form; the trigrams
    /// see case through the lower case of musl and see words through its
    /// word characters. A query and a term with the same key have the same
    /// trigrams when: each character that has the lower case of a
    /// character of the dictionary has also its musl lower case and its
    /// word class; no lower case of two characters can give a part of a
    /// term; and white space and quotes are never word characters.
    #[test]
    fn equal_keys_give_the_same_trigrams() {
        let chars = characters();
        let mut by_lower: BTreeMap<char, (char, bool)> = BTreeMap::new();
        for &t in &chars {
            let mut lower = t.to_lowercase();
            let (Some(l), None) = (lower.next(), lower.next()) else {
                panic!("{t:?} has a lower case of more than one character");
            };
            let class = (to_lower(t), is_word_char(t));
            assert_eq!(*by_lower.entry(l).or_insert(class), class, "{t:?}");
        }
        let lowers: BTreeSet<char> = by_lower.keys().copied().collect();
        for x in (0..=0x10_FFFF).filter_map(char::from_u32) {
            let lower: Vec<char> = x.to_lowercase().collect();
            if let [l] = lower[..] {
                if let Some(&class) = by_lower.get(&l) {
                    assert_eq!((to_lower(x), is_word_char(x)), class, "{x:?}");
                }
            } else {
                assert!(!lower.iter().all(|c| lowers.contains(c)), "{x:?}");
            }
            if x.is_whitespace() || QUOTES.contains(&x) {
                assert!(!is_word_char(x), "{x:?}");
            }
        }
    }

    #[test]
    fn a_text_and_its_key_have_the_same_trigrams() {
        for text in [
            "  Mot   DE passe ",
            "Bouton D'Alimentation",
            "ÉCRAN\ttactile",
        ] {
            assert_eq!(trigrams(text), trigrams(&term_key(text)), "{text:?}");
        }
    }
}
