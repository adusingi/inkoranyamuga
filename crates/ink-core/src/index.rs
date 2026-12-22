//! The search index: built once from a [`Dictionary`], then searched many
//! times without work per entry other than the trigram comparison.

use std::ops::Range;
use std::sync::OnceLock;

use crate::dictionary::{Dictionary, Entry};
use crate::pg_ctype::to_lower;
use crate::trigram::{Trigram, extract};

/// The three searched fields of an entry, as ranges into [`Index::trigrams`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fields {
    /// `headword_kin`.
    pub(crate) headword: Range<u32>,
    /// `english_text`: the English terms joined with one space.
    pub(crate) english: Range<u32>,
    /// `french_text`: the French terms joined with one space.
    pub(crate) french: Range<u32>,
}

/// A [`Dictionary`] with everything that search needs, computed once.
pub struct Index {
    pub(crate) dictionary: Dictionary,
    /// The trigram sets of all fields of all entries, one after the other.
    pub(crate) trigrams: Vec<Trigram>,
    /// For each entry (same position as `dictionary.entries`).
    pub(crate) fields: Vec<Fields>,
    /// For each entry: its position in headword order.
    pub(crate) rank: Vec<u32>,
    /// Entry positions in headword order.
    pub(crate) by_headword: Vec<u32>,
    /// For each entry: the lower case of the first headword character, as
    /// `ILIKE 'x%'` compares it; `None` for an empty headword.
    pub(crate) first_lower: Vec<Option<char>>,
    /// `(term key, entry position)` for English and French terms, sorted by
    /// key, then headword order. Built at the first [`Index::translate`]:
    /// search does not need it, and a Worker builds the index in the CPU
    /// time of a request.
    terms: OnceLock<Vec<(String, u32)>>,
}

/// Index positions fit in `u32`: the dictionary has far fewer entries.
pub(crate) fn pos(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
}

impl Index {
    /// Builds the index.
    pub fn new(dictionary: Dictionary) -> Self {
        let mut trigrams = Vec::new();
        let mut scratch = Vec::new();
        let mut text = String::new();
        let mut push = |s: &str, trigrams: &mut Vec<Trigram>| {
            extract(s, &mut scratch);
            let start = pos(trigrams.len());
            trigrams.extend_from_slice(&scratch);
            start..pos(trigrams.len())
        };
        let mut fields = Vec::with_capacity(dictionary.entries.len());
        for e in &dictionary.entries {
            let headword = push(&e.headword_kin, &mut trigrams);
            join(&e.english_terms, &mut text);
            let english = push(&text, &mut trigrams);
            join(&e.french_terms, &mut text);
            let french = push(&text, &mut trigrams);
            fields.push(Fields {
                headword,
                english,
                french,
            });
        }
        Self::with_trigrams(dictionary, trigrams, fields)
    }

    /// Builds the index from trigram sets that [`Index::new`] computed
    /// before (the stored form). The caller keeps `fields` in entry order
    /// and inside `trigrams`.
    pub(crate) fn with_trigrams(
        dictionary: Dictionary,
        trigrams: Vec<Trigram>,
        fields: Vec<Fields>,
    ) -> Self {
        let entries = &dictionary.entries;
        // PostgreSQL sorts the headwords with the database collation; on
        // the musl image `en_US.utf8` compares bytes, as `str` does here.
        // The id breaks ties between equal headwords.
        let mut by_headword: Vec<u32> = (0..entries.len()).map(pos).collect();
        by_headword.sort_by(|&a, &b| {
            let (a, b) = (&entries[a as usize], &entries[b as usize]);
            a.headword_kin.cmp(&b.headword_kin).then(a.id.cmp(&b.id))
        });
        let mut rank = vec![0; entries.len()];
        for (r, &i) in by_headword.iter().enumerate() {
            rank[i as usize] = pos(r);
        }

        let first_lower = entries
            .iter()
            .map(|e| e.headword_kin.chars().next().map(to_lower))
            .collect();

        Self {
            dictionary,
            trigrams,
            fields,
            rank,
            by_headword,
            first_lower,
            terms: OnceLock::new(),
        }
    }

    /// The indexed dictionary.
    pub fn dictionary(&self) -> &Dictionary {
        &self.dictionary
    }

    /// The trigram set of one field.
    pub(crate) fn set(&self, range: &Range<u32>) -> &[Trigram] {
        &self.trigrams[range.start as usize..range.end as usize]
    }

    /// The entry at a position.
    pub(crate) fn entry(&self, i: u32) -> &Entry {
        &self.dictionary.entries[i as usize]
    }

    /// The term list of [`Index::translate`], built at the first call.
    pub(crate) fn terms(&self) -> &[(String, u32)] {
        self.terms.get_or_init(|| {
            let mut terms: Vec<(String, u32)> = self
                .dictionary
                .entries
                .iter()
                .enumerate()
                .flat_map(|(i, e)| {
                    e.english_terms
                        .iter()
                        .chain(&e.french_terms)
                        .map(move |t| (term_key(t), pos(i)))
                })
                .collect();
            terms.sort_by(|a, b| {
                a.0.cmp(&b.0)
                    .then(self.rank[a.1 as usize].cmp(&self.rank[b.1 as usize]))
            });
            terms.dedup();
            terms
        })
    }
}

/// `terms.join(" ")` into a reused buffer.
fn join(terms: &[String], out: &mut String) {
    out.clear();
    for (i, t) in terms.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(t);
    }
}

/// The quote characters that one term can have in several forms: the ASCII
/// apostrophe and the forms that `normalizeQuotes` of `scripts/seed.ts`
/// replaces. The key writes all of them as `’`.
const QUOTES: [char; 7] = ['\'', '‘', '’', '‚', '‛', '`', '´'];

/// The key of a term for [`Index::translate`]: lower case, no surrounding
/// white space, each run of white space as one space, each quote as `’`.
pub(crate) fn term_key(term: &str) -> String {
    let mut key = String::with_capacity(term.len());
    for word in term.split_whitespace() {
        if !key.is_empty() {
            key.push(' ');
        }
        for c in word.chars().flat_map(char::to_lowercase) {
            key.push(if QUOTES.contains(&c) { '’' } else { c });
        }
    }
    key
}
