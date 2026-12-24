//! `find_terms`: the English and French terms of the dictionary in a text.
//!
//! The terms are already sorted by key (`term_order`, see `translate.rs`),
//! so the keys that start with a part of the text are one range of that
//! order. From each word start of the text, the search makes this range
//! smaller at each place where a word can end, and stops when it is
//! empty; the longest part of the text that is a whole key wins. About 70
//! terms have another key in a text ("Pare- feu" is "pare-feu", "Tripod,"
//! is "tripod"); they are in a second small sorted list, made once for an
//! index, and searched the same way.

use std::collections::BTreeMap;

use crate::index::{Index, TERMS};
use crate::sorted::{equal, loose_chars, narrow};
use crate::translate::key_chars;
use crate::view::EntryView;
use crate::words::{Words, loose_key, trim_end};

/// A language of the dictionary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Language {
    /// The headwords and synonyms.
    Kinyarwanda,
    /// The English terms.
    English,
    /// The French terms.
    French,
}

/// One term of the dictionary that a text has.
#[derive(Debug, Clone, PartialEq)]
pub struct Found<'a, 't> {
    /// The term, as the dictionary writes it (its first entry).
    pub term: &'a str,
    /// English, French, or both: the languages that have this term.
    pub languages: Vec<Language>,
    /// Every entry that has the term, in headword order.
    pub entries: Vec<EntryView<'a>>,
    /// The words of the text that matched, as they stand there; each form
    /// once, in the order of the text.
    pub forms: Vec<&'t str>,
    /// How many times the text has the term.
    pub count: usize,
    /// True when a form matched as the plural of the last word.
    pub plural: bool,
}

/// The longest match from one word start.
struct Match {
    end: usize,
    key: Vec<char>,
    plural: bool,
}

/// A part of each sorted list: the strict term order and the loose list.
#[derive(Debug, Clone, Copy)]
struct Ranges {
    strict: (usize, usize),
    loose: (usize, usize),
}

impl Ranges {
    fn is_empty(self) -> bool {
        self.strict.0 >= self.strict.1 && self.loose.0 >= self.loose.1
    }
}

/// The keys that the plural form `chars[ws..e]` (the last word) can come
/// from: `-ies` → `-y`, `-es`, `-s` (not `-ss`), `-x`. A stem has at least
/// three characters, or is an acronym in capitals before a small `s`
/// ("PCs").
fn stems(words: &Words<'_>, ws: usize, e: usize) -> Vec<Vec<char>> {
    let word = words.chars().get(ws..e).unwrap_or_default();
    let acronym = |n: usize| {
        n >= 2
            && words.span(e - 1, e) == "s"
            && !words.span(ws, ws + n).chars().any(char::is_lowercase)
    };
    let mut out = Vec::new();
    let mut add = |stem: &[char], extra: Option<char>| {
        let n = stem.len() + usize::from(extra.is_some());
        if n >= 3 || acronym(stem.len()) {
            out.push(stem.iter().copied().chain(extra).collect());
        }
    };
    if let [stem @ .., 'i', 'e', 's'] = word {
        add(stem, Some('y'));
    }
    if let [stem @ .., 'e', 's'] = word {
        add(stem, None);
    }
    if let [stem @ .., last, 's'] = word
        && *last != 's'
    {
        add(&[stem, &[*last]].concat(), None);
    }
    if let [stem @ .., 'x'] = word {
        add(stem, None);
    }
    out
}

impl Index {
    /// The terms whose key for a text is not their key for `translate`,
    /// sorted by that key, then headword order.
    pub(crate) fn loose_terms(&self) -> &[(Vec<char>, u32)] {
        self.loose.get_or_init(|| {
            let mut out: Vec<(Vec<char>, u32, u32)> = self
                .term_order()
                .iter()
                .filter_map(|&k| {
                    // The key first: about 70 of 4,600 terms have one, and
                    // the rank needs a search of the entry.
                    let key = loose_key(self.string(k))?;
                    let rank = self.rank.get(self.entry_of(k) as usize).copied();
                    Some((key, rank.unwrap_or(u32::MAX), k))
                })
                .collect();
            out.sort_unstable();
            out.into_iter().map(|(key, _, k)| (key, k)).collect()
        })
    }

    /// The ranges of both lists that start with `prefix`, inside `within`.
    fn narrow_both(&self, within: Ranges, prefix: &[char]) -> Ranges {
        let strict = |k: &u32| key_chars(self.string(*k));
        Ranges {
            strict: narrow(self.term_order(), within.strict, strict, prefix),
            loose: narrow(self.loose_terms(), within.loose, loose_chars, prefix),
        }
    }

    fn all_terms(&self) -> Ranges {
        Ranges {
            strict: (0, self.term_order().len()),
            loose: (0, self.loose_terms().len()),
        }
    }

    /// The string numbers of the terms with exactly `key`, in either list.
    pub(crate) fn strings_with(&self, key: &[char]) -> Vec<u32> {
        self.strings_in(self.narrow_both(self.all_terms(), key), key)
    }

    fn strings_in(&self, ranges: Ranges, key: &[char]) -> Vec<u32> {
        let strict = |k: &u32| key_chars(self.string(*k));
        let mut out: Vec<u32> = equal(self.term_order(), ranges.strict, strict, key)
            .copied()
            .collect();
        for (_, k) in equal(self.loose_terms(), ranges.loose, loose_chars, key) {
            if !out.contains(k) {
                out.push(*k);
            }
        }
        out
    }

    /// True when one of the lists has a term with exactly `key` in `ranges`.
    fn has(&self, ranges: Ranges, key: &[char]) -> bool {
        let strict = |k: &u32| key_chars(self.string(*k));
        equal(self.term_order(), ranges.strict, strict, key)
            .next()
            .is_some()
            || equal(self.loose_terms(), ranges.loose, loose_chars, key)
                .next()
                .is_some()
    }

    /// English or French: the language of term string `k`.
    pub(crate) fn language_of(&self, k: u32) -> Language {
        let record = self.parts.records.get(self.entry_of(k) as usize);
        match record {
            Some(r) if k >= r.first + TERMS + r.english => Language::French,
            _ => Language::English,
        }
    }

    /// The longest term of the text from the word start `s`.
    fn longest(&self, words: &Words<'_>, s: usize) -> Option<Match> {
        let chars = words.chars();
        let mut ranges = self.all_terms();
        // The ranges of `chars[s..ws]`, where `ws` starts the last word.
        let mut at_word = ranges;
        let mut best = None;
        for e in (s + 1..=words.len()).filter(|&e| words.is_end(e)) {
            let prefix = chars.get(s..e).unwrap_or_default();
            ranges = self.narrow_both(ranges, prefix);
            // "tripod," is the term "Tripod,", but "tripod" before it is
            // the same term without the comma: keep the shorter form.
            let same = |m: &Match| m.key.as_slice() == trim_end(prefix);
            if self.has(ranges, prefix) {
                if !best.as_ref().is_some_and(same) {
                    let key = prefix.to_vec();
                    best = Some(Match {
                        end: e,
                        key,
                        plural: false,
                    });
                }
            } else if words.inner(e - 1) {
                let ws = words.word_start(e);
                let head = chars.get(s..ws).unwrap_or_default();
                for stem in stems(words, ws, e) {
                    let key: Vec<char> = head.iter().copied().chain(stem).collect();
                    let within = self.narrow_both(at_word, &key);
                    if self.has(within, &key) {
                        best = Some(Match {
                            end: e,
                            key,
                            plural: true,
                        });
                        break;
                    }
                }
            }
            if words.is_start(e) {
                at_word = ranges;
            }
            if ranges.is_empty() {
                break;
            }
        }
        best
    }

    /// Every English and French term of the dictionary in `text`, in the
    /// order of the text: whole words only, the longest term first, and a
    /// plural of the last word also matches. Case, white space and the
    /// form of the apostrophe do not count (the key of [`Index::translate`]).
    pub fn find_terms<'a, 't>(&'a self, text: &'t str) -> Vec<Found<'a, 't>> {
        let words = Words::new(text);
        let mut found: Vec<Found<'a, 't>> = Vec::new();
        let mut seen: BTreeMap<Vec<char>, usize> = BTreeMap::new();
        let mut s = 0;
        while s < words.len() {
            let Some(m) = words.is_start(s).then(|| self.longest(&words, s)).flatten() else {
                s += 1;
                continue;
            };
            let form = words.span(s, m.end);
            if let Some(f) = seen.get(&m.key).and_then(|&i| found.get_mut(i)) {
                f.count += 1;
                f.plural |= m.plural;
                if !f.forms.contains(&form) {
                    f.forms.push(form);
                }
            } else if let Some(f) = self.found(&m.key, form, m.plural) {
                seen.insert(m.key, found.len());
                found.push(f);
            }
            s = m.end;
        }
        found
    }

    /// The result for the term with `key`, first seen as `form`.
    fn found<'a, 't>(&'a self, key: &[char], form: &'t str, plural: bool) -> Option<Found<'a, 't>> {
        let strings = self.strings_with(key);
        let first = *strings.first()?;
        let mut languages: Vec<Language> = strings.iter().map(|&k| self.language_of(k)).collect();
        languages.sort_unstable();
        languages.dedup();
        Some(Found {
            term: self.string(first),
            languages,
            entries: self.entries_of(&strings),
            forms: vec![form],
            count: 1,
            plural,
        })
    }

    /// The entries of the strings `ks`, each once, in headword order.
    pub(crate) fn entries_of(&self, ks: &[u32]) -> Vec<EntryView<'_>> {
        let mut at: Vec<(u32, u32)> = ks
            .iter()
            .map(|&k| {
                let i = self.entry_of(k);
                (self.rank.get(i as usize).copied().unwrap_or(u32::MAX), i)
            })
            .collect();
        at.sort_unstable();
        at.dedup();
        at.into_iter().filter_map(|(_, i)| self.entry(i)).collect()
    }
}
