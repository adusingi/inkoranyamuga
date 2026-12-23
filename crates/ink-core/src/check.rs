//! `check_translation`: does a Kinyarwanda translation have the headwords
//! of the terms of its English or French source?
//!
//! The test is plain: the headword or a synonym of an entry of the term
//! stands in the translation as whole words, in the key form of `Words`.
//! Kinyarwanda changes the form of a word (a plural, a joined vowel), so a
//! term that is not found may still be translated well; this module never
//! guesses such a form.

use std::iter::once;

use crate::find::Found;
use crate::index::Index;
use crate::synonym::synonyms;
use crate::words::Words;

/// One term of a source, and what the translation has of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked<'a, 't, 'u> {
    /// The term, as [`Index::find_terms`] gives it.
    pub found: Found<'a, 't>,
    /// The Kinyarwanda forms that count: the headword and the synonyms of
    /// each entry, each once.
    pub headwords: Vec<&'a str>,
    /// The words of the translation that are one of `headwords`, as they
    /// stand there; `None` when the translation has none of them.
    pub used: Option<&'u str>,
}

impl Index {
    /// For each term of `source` (see [`Index::find_terms`]): the
    /// headwords of its entries, and the first of them that `translation`
    /// has as whole words.
    pub fn check_translation<'a, 't, 'u>(
        &'a self,
        source: &'t str,
        translation: &'u str,
    ) -> Vec<Checked<'a, 't, 'u>> {
        let words = Words::new(translation);
        self.find_terms(source)
            .into_iter()
            .map(|found| {
                let mut headwords = Vec::new();
                let mut keys: Vec<Vec<char>> = Vec::new();
                let forms = found.entries.iter().flat_map(|e| {
                    let more = e.synonym_kin.into_iter().flat_map(synonyms);
                    once(e.headword_kin).chain(more)
                });
                for form in forms {
                    let key = Words::new(form).trimmed().to_vec();
                    if !key.is_empty() && !keys.contains(&key) {
                        keys.push(key);
                        headwords.push(form);
                    }
                }
                let used = keys
                    .iter()
                    .find_map(|key| words.find(key))
                    .map(|(a, b)| words.span(a, b));
                Checked {
                    found,
                    headwords,
                    used,
                }
            })
            .collect()
    }
}
