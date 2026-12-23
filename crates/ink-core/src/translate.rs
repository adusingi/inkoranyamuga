//! `translate`: from an English or French term to the Kinyarwanda entries.
//!
//! The terms are kept in one order: by key (see [`term_key`]), then by the
//! headword order of their entry, then by string number. The writer
//! stores this order; the first `translate` of an index checks it with
//! one comparison for each term and no allocation, and builds it again
//! when it is wrong, so a damaged order never gives a wrong answer.

use std::cmp::Ordering;

use crate::index::{Index, Record, TERMS, pos};
use crate::view::EntryView;

/// The quote characters that one term can have in several forms: the ASCII
/// apostrophe and the forms that `normalizeQuotes` of `scripts/seed.ts`
/// replaces. The key writes all of them as `’`.
pub(crate) const QUOTES: [char; 7] = ['\'', '‘', '’', '‚', '‛', '`', '´'];

/// A character with each quote as `’`.
fn quote(c: char) -> char {
    if !c.is_ascii_alphanumeric() && QUOTES.contains(&c) {
        '’'
    } else {
        c
    }
}

/// The key form of one character that is not white space: its lower case,
/// with each quote as `’`. [`term_key`] and the text key of `find_terms`
/// (`words.rs`) both use it.
pub(crate) fn fold(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase().map(quote)
}

/// The characters of [`term_key`], without allocation. One hand-written
/// iterator, with a fast path for ASCII, because every comparison of a key
/// (the term order, `translate`, `find_terms`, `suggest`) runs it.
#[derive(Debug, Clone)]
pub(crate) struct KeyChars<'a> {
    rest: std::str::Chars<'a>,
    /// The rest of a lower case of more than one character.
    lower: Option<std::char::ToLowercase>,
    /// The character after a space that was just given.
    held: Option<char>,
    started: bool,
}

impl Iterator for KeyChars<'_> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        if let Some(c) = self.lower.as_mut().and_then(Iterator::next) {
            return Some(quote(c));
        }
        self.lower = None;
        let c = match self.held.take() {
            Some(c) => c,
            None => {
                let mut space = false;
                loop {
                    let c = self.rest.next()?;
                    if c.is_whitespace() {
                        space = true;
                    } else if space && self.started {
                        self.held = Some(c);
                        return Some(' ');
                    } else {
                        break c;
                    }
                }
            }
        };
        self.started = true;
        if c.is_ascii() {
            return Some(quote(c.to_ascii_lowercase()));
        }
        let mut lower = c.to_lowercase();
        let first = lower.next().unwrap_or(c);
        if lower.len() > 0 {
            self.lower = Some(lower);
        }
        Some(quote(first))
    }
}

/// The characters of [`term_key`], without allocation.
pub(crate) fn key_chars(term: &str) -> KeyChars<'_> {
    KeyChars {
        rest: term.chars(),
        lower: None,
        held: None,
        started: false,
    }
}

/// The key of a term: lower case, no surrounding white space, each run of
/// white space as one space, each quote as `’`.
pub(crate) fn term_key(term: &str) -> String {
    key_chars(term).collect()
}

/// True when `term` has the key `key` (a [`term_key`]): the one meaning
/// of "exact" for `translate` and for [`crate::Order::ExactFirst`].
pub(crate) fn has_key(term: &str, key: &str) -> bool {
    key_chars(term).eq(key.chars())
}

/// The string numbers of the terms of each entry: `(k, entry position)`.
fn term_strings(records: &[Record]) -> impl Iterator<Item = (u32, u32)> + '_ {
    records.iter().enumerate().flat_map(|(i, r)| {
        let first = r.first + TERMS;
        (first..first + r.english + r.french).map(move |k| (k, pos(i)))
    })
}

/// The term order of `records`, sorted with one key for each term;
/// `string(k)` is string `k`.
pub(crate) fn sort_terms<'a>(
    records: &[Record],
    rank: &[u32],
    string: impl Fn(u32) -> &'a str,
) -> Vec<u32> {
    let rank_of = |i: u32| rank.get(i as usize).copied().unwrap_or(u32::MAX);
    let mut keyed: Vec<(String, u32, u32)> = term_strings(records)
        .map(|(k, i)| (term_key(string(k)), rank_of(i), k))
        .collect();
    keyed.sort_unstable();
    keyed.into_iter().map(|(_, _, k)| k).collect()
}

impl Index {
    /// The order of two terms (string numbers).
    fn compare_terms(&self, a: u32, b: u32) -> Ordering {
        let rank = |k| self.rank.get(self.entry_of(k) as usize).copied();
        key_chars(self.string(a))
            .cmp(key_chars(self.string(b)))
            .then_with(|| rank(a).cmp(&rank(b)))
            .then(a.cmp(&b))
    }

    /// The checked term order.
    pub(crate) fn term_order(&self) -> &[u32] {
        let rebuilt = self.term_order.get_or_init(|| {
            let stored = &self.parts.term_order;
            let sorted = stored
                .windows(2)
                .all(|w| self.compare_terms(w[0], w[1]) == Ordering::Less);
            (!sorted).then(|| sort_terms(&self.parts.records, &self.rank, |k| self.string(k)))
        });
        rebuilt.as_deref().unwrap_or(&self.parts.term_order)
    }

    /// The entries that have `term` as one of their English or French terms.
    ///
    /// The match is exact, but ignores case and surrounding white space; a
    /// run of white space is one space, and the quote forms `'`, `‘`, `’`,
    /// `‚`, `‛`, `` ` `` and `´` are equal (171 English and French terms
    /// have a quote, in two forms).
    /// One term can belong to several entries (60 English terms do); all of
    /// them come back, each once, in headword order.
    ///
    /// ```
    /// # let json = r#"[{"entry_id":"x-1","headword_kin":"Mudasobwa",
    /// #   "english_terms":["Computer"],"french_terms":["Ordinateur"],
    /// #   "domain":"Ikoranabuhanga rya mudasobwa.","definition_kin":"…"}]"#;
    /// let index = ink_core::Index::new(ink_core::Dictionary::from_json(json)?);
    /// let found = index.translate("  ORDINATEUR ");
    /// assert_eq!(found[0].headword_kin, "Mudasobwa");
    /// assert!(index.translate("ordina").is_empty());
    /// # Ok::<(), ink_core::LoadError>(())
    /// ```
    pub fn translate(&self, term: &str) -> Vec<EntryView<'_>> {
        let key = term_key(term);
        let order = self.term_order();
        let key_of = |k: u32| key_chars(self.string(k));
        let start = order.partition_point(|&k| key_of(k).lt(key.chars()));
        let mut found: Vec<EntryView<'_>> = Vec::new();
        for &k in order.get(start..).unwrap_or_default() {
            if !has_key(self.string(k), &key) {
                break;
            }
            let Some(entry) = self.entry(self.entry_of(k)) else {
                continue;
            };
            // Sorted by headword order, so a repeat is next to its twin.
            if found.last().is_none_or(|last| last.id != entry.id) {
                found.push(entry);
            }
        }
        found
    }
}
