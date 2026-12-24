//! `suggest`: terms that start with what a person types.
//!
//! The English and French terms that start with the prefix are one range
//! of the term order (see `find.rs`). The Kinyarwanda headwords are not in
//! a key order, so they are read one by one; most differ from the prefix
//! at the first character. Terms with a later word that starts with the
//! prefix need a read of every term, and only when the first two groups
//! have fewer than `limit` suggestions.
//!
//! The fill dashes of the book in the prefix count as the space of the
//! headword (see `fill_dashes.rs`).

use std::iter::once;

use crate::fill_dashes::without_fill_dashes;
use crate::find::Language;
use crate::index::{HEADWORD, Index, SYNONYM};
use crate::sorted::{loose_chars, narrow, starts_with};
use crate::synonym::synonyms;
use crate::translate::{fold, key_chars};
use crate::view::EntryView;
use crate::words::{Words, is_word_char, loose_key};

/// One suggestion.
#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion<'a> {
    /// The term that starts with the prefix, as the dictionary writes it.
    pub term: &'a str,
    /// The language of `term`.
    pub language: Language,
    /// The entry of the term.
    pub entry: EntryView<'a>,
}

/// A term before the sort: its group (0 the exact term, 1 a start, 2 a
/// later word), the term, its language and the entry position.
type Candidate<'a> = (u8, &'a str, Language, u32);

/// The group of a key (`key()` gives it) that starts with `prefix`: 0
/// when it is `prefix`, else 1.
fn start_group<I: Iterator<Item = char>>(key: impl Fn() -> I, prefix: &[char]) -> Option<u8> {
    starts_with(key(), prefix).then(|| u8::from(key().count() != prefix.len()))
}

/// True when a word after the first one of `term` starts with `prefix`
/// (a key). The words are read on the text itself, with a quick test of
/// the first character; only the key of `translate` counts here.
fn later_word(term: &str, prefix: &[char]) -> bool {
    let Some(&first) = prefix.first() else {
        return false;
    };
    if first.is_ascii() {
        // Fast path: only the places of the first letter, in either case.
        let (small, capital) = (first as u8, first.to_ascii_uppercase() as u8);
        let after_word = |at: usize| {
            let before = term.get(..at).and_then(|head| head.chars().next_back());
            before.is_some_and(|c| !is_word_char(c))
        };
        return term.bytes().enumerate().skip(1).any(|(at, b)| {
            (b == small || b == capital)
                && after_word(at)
                && starts_with(key_chars(term.get(at..).unwrap_or_default()), prefix)
        });
    }
    let mut in_word = true;
    for (at, c) in term.char_indices() {
        let word = is_word_char(c);
        if word
            && !in_word
            && fold(c).next() == Some(first)
            && starts_with(key_chars(term.get(at..).unwrap_or_default()), prefix)
        {
            return true;
        }
        in_word = word;
    }
    false
}

/// The group of `term` for `prefix` ([`start_group`]), with its key under
/// the rules of a text.
fn group_of(term: &str, prefix: &[char]) -> Option<u8> {
    match loose_key(term) {
        Some(key) => start_group(|| key.iter().copied(), prefix),
        None => start_group(|| key_chars(term), prefix),
    }
}

impl Index {
    /// The Kinyarwanda forms of every entry: the headword, then the
    /// synonyms.
    fn kinyarwanda(&self) -> impl Iterator<Item = (&str, u32)> + '_ {
        self.parts.records.iter().enumerate().flat_map(|(i, r)| {
            let i = crate::index::pos(i);
            let synonym = r.has_synonym.then(|| self.string(r.first + SYNONYM));
            once(self.string(r.first + HEADWORD))
                .chain(synonym.into_iter().flat_map(synonyms))
                .map(move |s| (s, i))
        })
    }

    /// At most `limit` terms in Kinyarwanda, English or French that start
    /// with `prefix`: the exact term first, then the terms that start with
    /// it, then the terms with a later word that starts with it; shorter
    /// terms first in each group. Case, white space and the form of the
    /// apostrophe do not count, and the fill dashes of the book are the
    /// space of the headword.
    pub fn suggest(&self, prefix: &str, limit: usize) -> Vec<Suggestion<'_>> {
        let prefix = without_fill_dashes(prefix);
        let words = Words::new(&prefix);
        let p = words.chars();
        if p.is_empty() || limit == 0 {
            return Vec::new();
        }
        let strict = |k: &u32| key_chars(self.string(*k));
        let order = self.term_order();
        let loose = self.loose_terms();
        let mut found: Vec<Candidate<'_>> = Vec::new();
        let (lo, hi) = narrow(order, (0, order.len()), strict, p);
        for &k in order.get(lo..hi).unwrap_or_default() {
            let group = start_group(|| strict(&k), p).unwrap_or(1);
            found.push((group, self.string(k), self.language_of(k), self.entry_of(k)));
        }
        let (lo, hi) = narrow(loose, (0, loose.len()), loose_chars, p);
        for item in loose.get(lo..hi).unwrap_or_default() {
            let k = item.1;
            let group = start_group(|| loose_chars(item), p).unwrap_or(1);
            found.push((group, self.string(k), self.language_of(k), self.entry_of(k)));
        }
        for (term, i) in self.kinyarwanda() {
            if let Some(group) = group_of(term, p) {
                found.push((group, term, Language::Kinyarwanda, i));
            }
        }
        let mut out = self.best(found, limit);
        if out.len() < limit {
            let terms = order
                .iter()
                .map(|&k| (self.string(k), self.language_of(k), self.entry_of(k)));
            let kin = self
                .kinyarwanda()
                .map(|(s, i)| (s, Language::Kinyarwanda, i));
            let later: Vec<Candidate<'_>> = kin
                .chain(terms)
                .filter(|(term, ..)| later_word(term, p) && group_of(term, p).is_none())
                .map(|(term, language, i)| (2, term, language, i))
                .collect();
            let more = self.best(later, limit - out.len());
            out.extend(more);
        }
        out
    }

    /// The candidates in suggestion order, each term of an entry once, at
    /// most `limit`.
    fn best<'a>(&'a self, mut found: Vec<Candidate<'a>>, limit: usize) -> Vec<Suggestion<'a>> {
        let rank = |i: u32| self.rank.get(i as usize).copied();
        found.sort_by(|a, b| {
            (a.0, a.1.chars().count())
                .cmp(&(b.0, b.1.chars().count()))
                .then_with(|| key_chars(a.1).cmp(key_chars(b.1)))
                .then(a.2.cmp(&b.2))
                .then_with(|| rank(a.3).cmp(&rank(b.3)))
        });
        let mut out: Vec<Suggestion<'a>> = Vec::new();
        for (_, term, language, i) in found {
            if out.len() >= limit {
                break;
            }
            let twin = |s: &Suggestion<'_>| {
                s.entry.id == self.entry(i).map_or(0, |e| e.id)
                    && key_chars(s.term).eq(key_chars(term))
            };
            if out.iter().any(twin) {
                continue;
            }
            if let Some(entry) = self.entry(i) {
                out.push(Suggestion {
                    term,
                    language,
                    entry,
                });
            }
        }
        out
    }
}
