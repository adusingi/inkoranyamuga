//! The search index: one text with all strings of the dictionary, and
//! tables of positions into it. [`Index::new`] builds it from a
//! [`Dictionary`]; [`Index::from_stored`] reads it from its stored form,
//! which is the same text. Entries are read as [`EntryView`]s.

use std::ops::Range;
use std::sync::OnceLock;

use crate::dictionary::{Dictionary, Domain};
use crate::pg_ctype::to_lower;
use crate::trigram::Trigram;
use crate::view::{EntryView, Terms};

/// The strings of one entry, in this order, are strings `first`,
/// `first + 1` … of [`Parts::bounds`].
pub(crate) const ENTRY_ID: u32 = 0;
/// See [`ENTRY_ID`].
pub(crate) const HEADWORD: u32 = 1;
/// See [`ENTRY_ID`]; empty when the entry has none.
pub(crate) const PRONUNCIATION: u32 = 2;
/// See [`ENTRY_ID`]; empty when the entry has none.
pub(crate) const SYNONYM: u32 = 3;
/// See [`ENTRY_ID`]: the English terms, then the French terms, then the
/// definition.
pub(crate) const TERMS: u32 = 4;

/// One entry without its strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) id: u32,
    pub(crate) domain_id: u32,
    pub(crate) source_page: Option<i32>,
    pub(crate) source_year: Option<i32>,
    /// The position in [`Parts::bounds`] of the entry's first string.
    pub(crate) first: u32,
    /// The number of English terms.
    pub(crate) english: u32,
    /// The number of French terms.
    pub(crate) french: u32,
    pub(crate) has_pronunciation: bool,
    pub(crate) has_synonym: bool,
    /// The field numbers of its synonyms in [`Postings`], one for each
    /// synonym (see `synonym.rs`); empty for most entries.
    pub(crate) synonyms: Range<u32>,
}

/// The trigram sets of the searched fields, as an inverted index: for each
/// trigram, the fields that have it. Field `3 * i` is the headword of the
/// entry at position `i`, `3 * i + 1` its English terms joined with one
/// space, `3 * i + 2` its French terms; then one field for each synonym, in
/// entry order ([`Record::synonyms`]). A search reads only the fields of
/// the trigrams of its query, not every set.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Postings {
    /// The different trigrams, sorted.
    pub(crate) keys: Vec<Trigram>,
    /// The fields of `keys[t]` are `fields[starts[t]..starts[t + 1]]`.
    pub(crate) starts: Vec<u32>,
    /// Field numbers; sorted and unique for each trigram.
    pub(crate) fields: Vec<u32>,
    /// The number of trigrams of each field.
    pub(crate) lengths: Vec<u32>,
}

impl Postings {
    /// For each field: how many trigrams of `q` (sorted and unique) it has.
    pub(crate) fn shared(&self, q: &[Trigram]) -> Vec<u32> {
        let mut shared = vec![0u32; self.lengths.len()];
        for t in q {
            let Ok(k) = self.keys.binary_search(t) else {
                continue;
            };
            let (start, end) = (self.starts.get(k), self.starts.get(k + 1));
            let range = start.zip(end).map(|(&a, &b)| a as usize..b as usize);
            let fields = range.and_then(|r| self.fields.get(r)).unwrap_or_default();
            for &f in fields {
                if let Some(n) = shared.get_mut(f as usize) {
                    *n += 1;
                }
            }
        }
        shared
    }

    /// The number of trigrams of field `f`.
    pub(crate) fn len(&self, f: u32) -> usize {
        self.lengths.get(f as usize).map_or(0, |&n| n as usize)
    }
}

/// What an [`Index`] is made of; the writer and the reader of the stored
/// form both give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Parts {
    /// The stored text.
    pub(crate) text: String,
    pub(crate) domains: Vec<Domain>,
    /// String `k` is `text[bounds[k]..bounds[k + 1]]`: the domain names,
    /// then the strings of each entry. Each bound is a character boundary
    /// of `text`, and they do not go down.
    pub(crate) bounds: Vec<u32>,
    pub(crate) records: Vec<Record>,
    /// The trigrams of every searched field.
    pub(crate) postings: Postings,
    /// Entry positions in headword order.
    pub(crate) by_headword: Vec<u32>,
    /// Every English and French term, as its string number, in the order of
    /// [`Index::translate`] (see `translate.rs`). The reader checks that it
    /// has each term once; the first `translate` checks the order.
    pub(crate) term_order: Vec<u32>,
}

impl Parts {
    /// String `k` of the text. Every bound was checked when the parts were
    /// made, so this never falls back to `""`.
    pub(crate) fn string(&self, k: u32) -> &str {
        match (self.bounds.get(k as usize), self.bounds.get(k as usize + 1)) {
            (Some(&start), Some(&end)) => self
                .text
                .get(start as usize..end as usize)
                .unwrap_or_default(),
            _ => "",
        }
    }
}

/// For each entry: its position in headword order.
pub(crate) fn ranks(by_headword: &[u32]) -> Vec<u32> {
    let mut rank = vec![0; by_headword.len()];
    for (r, &i) in by_headword.iter().enumerate() {
        if let Some(slot) = rank.get_mut(i as usize) {
            *slot = pos(r);
        }
    }
    rank
}

/// A dictionary with everything that search needs.
pub struct Index {
    pub(crate) parts: Parts,
    /// For each entry: its position in headword order.
    pub(crate) rank: Vec<u32>,
    /// For each entry: the lower case of the first headword character, as
    /// `ILIKE 'x%'` compares it; `None` for an empty headword.
    pub(crate) first_lower: Vec<Option<char>>,
    /// The checked term order, at the first [`Index::translate`]: `None`
    /// when [`Parts::term_order`] is right, else the order built again.
    pub(crate) term_order: OnceLock<Option<Vec<u32>>>,
    /// The English and French terms whose key for a text differs from the
    /// key of `translate` ("Pare- feu", "Tripod,"), sorted by that key; at
    /// the first `find_terms` or `suggest` (see `find.rs`).
    pub(crate) loose: OnceLock<Vec<(Vec<char>, u32)>>,
}

/// Index positions fit in `u32`: the dictionary has far fewer entries.
pub(crate) fn pos(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
}

impl Index {
    /// Builds the index.
    pub fn new(dictionary: Dictionary) -> Self {
        Self::from_parts(crate::stored::write(&dictionary))
    }

    /// The index of parts that the writer made or the reader checked.
    pub(crate) fn from_parts(parts: Parts) -> Self {
        let mut index = Self {
            rank: ranks(&parts.by_headword),
            parts,
            first_lower: Vec::new(),
            term_order: OnceLock::new(),
            loose: OnceLock::new(),
        };
        index.first_lower = index
            .entries()
            .map(|e| e.headword_kin.chars().next().map(to_lower))
            .collect();
        index
    }

    /// The number of entries.
    pub fn len(&self) -> usize {
        self.parts.records.len()
    }

    /// True when the index has no entry.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The entries in source order (by [`EntryView::id`]).
    pub fn entries(&self) -> impl ExactSizeIterator<Item = EntryView<'_>> + '_ {
        self.parts.records.iter().map(|r| self.view(r))
    }

    /// The domains in id order; `domains()[i].id == i + 1`.
    pub fn domains(&self) -> &[Domain] {
        &self.parts.domains
    }

    /// The domain with this id.
    pub fn domain(&self, id: u32) -> Option<&Domain> {
        self.parts.domains.iter().find(|d| d.id == id)
    }

    /// String `k` of the text.
    pub(crate) fn string(&self, k: u32) -> &str {
        self.parts.string(k)
    }

    /// The position of the entry that has string `k`.
    pub(crate) fn entry_of(&self, k: u32) -> u32 {
        let after = self.parts.records.partition_point(|r| r.first <= k);
        pos(after.saturating_sub(1))
    }

    /// `count` strings from string `k`, as a term list.
    fn terms_at(&self, k: u32, count: u32) -> Terms<'_> {
        let (k, end) = (k as usize, k as usize + count as usize + 1);
        let bounds = self.parts.bounds.get(k..end).unwrap_or_default();
        Terms::new(&self.parts.text, bounds)
    }

    /// The entry at a position (`0..len()`).
    pub(crate) fn entry(&self, i: u32) -> Option<EntryView<'_>> {
        self.parts.records.get(i as usize).map(|r| self.view(r))
    }

    /// The view of one record.
    fn view<'a>(&'a self, r: &Record) -> EntryView<'a> {
        let at = |slot| self.string(r.first + slot);
        let french_at = r.first + TERMS + r.english;
        EntryView {
            id: r.id,
            entry_id: at(ENTRY_ID),
            headword_kin: at(HEADWORD),
            pronunciation: r.has_pronunciation.then(|| at(PRONUNCIATION)),
            synonym_kin: r.has_synonym.then(|| at(SYNONYM)),
            english_terms: self.terms_at(r.first + TERMS, r.english),
            french_terms: self.terms_at(french_at, r.french),
            definition_kin: self.string(french_at + r.french),
            source_page: r.source_page,
            source_year: r.source_year,
            domain_id: r.domain_id,
        }
    }

    /// The domain id of the entry at a position.
    pub(crate) fn domain_of(&self, i: u32) -> u32 {
        self.parts
            .records
            .get(i as usize)
            .map_or(0, |r| r.domain_id)
    }
}
