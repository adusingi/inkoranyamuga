//! The writer of the stored text (layout in `mod.rs`), in form 3 and in
//! the form 2 of the Workers before ticket 22. Both forms have the same
//! strings, orders and numbers, except the trigram numbers of each entry
//! and the trigram area.

use std::ops::Range;

use super::postings::{invert, push_postings};
use super::{END, HEAD, HEAD_2};
use crate::codec::{push_trigram, push_varint};
use crate::dictionary::{Dictionary, Domain};
use crate::index::{Parts, Record, pos, ranks};
use crate::synonym::synonyms;
use crate::translate::sort_terms;
use crate::trigram::{Trigram, extract};

/// Which stored form to write.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// `ink-index/2|`: the trigram counts of the three fields of each
    /// entry, and every set in the trigram area.
    Two,
    /// `ink-index/3|`: the number of synonyms of each entry, and the
    /// inverted index of all fields in the trigram area.
    Three,
}

/// The number code of an optional source number: 0 for none, else the
/// zigzag code + 1 (`0 → 1`, `-1 → 2`, `1 → 3` …).
pub(super) fn optional_number(n: Option<i32>) -> u64 {
    n.map_or(0, |n| u64::from((n << 1 ^ n >> 31).cast_unsigned()) + 1)
}

/// The text and the positions while they are written.
struct Writer {
    numbers: String,
    strings: String,
    /// The end of each string in `strings`.
    ends: Vec<usize>,
}

impl Writer {
    fn number(&mut self, n: impl Into<u64>) {
        push_varint(&mut self.numbers, n.into());
    }

    fn string(&mut self, s: &str) {
        self.number(pos(s.len()));
        self.strings.push_str(s);
        self.ends.push(self.strings.len());
    }

    /// An optional string: length + 1, or 0 and an empty string.
    fn optional(&mut self, s: Option<&str>) {
        let code = s.map_or(0, |s| u64::from(pos(s.len())) + 1);
        self.number(code);
        self.strings.push_str(s.unwrap_or_default());
        self.ends.push(self.strings.len());
    }

    fn terms(&mut self, terms: &[String]) {
        self.number(pos(terms.len()));
        for t in terms {
            self.string(t);
        }
    }
}

/// The trigram sets of all fields, one after the other.
#[derive(Default)]
struct Sets {
    trigrams: Vec<Trigram>,
    /// The range in `trigrams` of each field, in field order.
    fields: Vec<Range<u32>>,
    scratch: Vec<Trigram>,
    joined: String,
}

impl Sets {
    fn field(&mut self, text: &str) -> Range<u32> {
        extract(text, &mut self.scratch);
        let start = pos(self.trigrams.len());
        self.trigrams.extend_from_slice(&self.scratch);
        let range = start..pos(self.trigrams.len());
        self.fields.push(range.clone());
        range
    }

    /// The trigram set of each field.
    fn sets(&self) -> impl Iterator<Item = &[Trigram]> + '_ {
        let all = &self.trigrams;
        let set = |r: &Range<u32>| all.get(r.start as usize..r.end as usize);
        self.fields.iter().map(move |r| set(r).unwrap_or_default())
    }

    /// The field of `terms.join(" ")`.
    fn terms(&mut self, terms: &[String]) -> Range<u32> {
        let mut joined = std::mem::take(&mut self.joined);
        joined.clear();
        for (i, t) in terms.iter().enumerate() {
            if i > 0 {
                joined.push(' ');
            }
            joined.push_str(t);
        }
        let range = self.field(&joined);
        self.joined = joined;
        range
    }
}

/// The stored text (form 3) of `dict` and the parts of its index.
///
/// Positions are `u32`: a text above 4 GiB gives wrong positions, which
/// [`read`](super::read()) refuses.
pub(crate) fn write(dict: &Dictionary) -> Parts {
    write_form(dict, Form::Three)
}

/// The stored text in form 2, which the Workers before ticket 22 read.
pub(crate) fn write_form_2(dict: &Dictionary) -> String {
    write_form(dict, Form::Two).text
}

fn write_form(dict: &Dictionary, form: Form) -> Parts {
    let mut w = Writer {
        numbers: String::new(),
        strings: String::new(),
        ends: Vec::new(),
    };
    // The headword, English and French field of each entry, then the
    // synonyms of all entries (form 3).
    let mut sets = Sets::default();
    let mut synonym_sets = Sets::default();
    let synonym_base = pos(dict.entries.len().saturating_mul(3));
    w.number(pos(dict.domains.len()));
    w.number(pos(dict.entries.len()));
    for d in &dict.domains {
        w.number(d.id);
        w.string(&d.name);
    }
    let mut records = Vec::with_capacity(dict.entries.len());
    for e in &dict.entries {
        let first = pos(w.ends.len());
        w.number(e.id);
        w.number(e.domain_id);
        w.number(optional_number(e.source_page));
        w.number(optional_number(e.source_year));
        w.string(&e.entry_id);
        w.string(&e.headword_kin);
        w.optional(e.pronunciation.as_deref());
        w.optional(e.synonym_kin.as_deref());
        w.terms(&e.english_terms);
        w.terms(&e.french_terms);
        w.string(&e.definition_kin);
        let fields = [
            sets.field(&e.headword_kin),
            sets.terms(&e.english_terms),
            sets.terms(&e.french_terms),
        ];
        let first_synonym = synonym_base + pos(synonym_sets.fields.len());
        for synonym in e.synonym_kin.as_deref().into_iter().flat_map(synonyms) {
            synonym_sets.field(synonym);
        }
        let synonym_fields = first_synonym..synonym_base + pos(synonym_sets.fields.len());
        match form {
            Form::Two => fields.iter().for_each(|r| w.number(r.end - r.start)),
            Form::Three => w.number(synonym_fields.end - synonym_fields.start),
        }
        records.push(Record {
            id: e.id,
            domain_id: e.domain_id,
            source_page: e.source_page,
            source_year: e.source_year,
            first,
            english: pos(e.english_terms.len()),
            french: pos(e.french_terms.len()),
            has_pronunciation: e.pronunciation.is_some(),
            has_synonym: e.synonym_kin.is_some(),
            synonyms: synonym_fields,
        });
    }
    // PostgreSQL sorts the headwords with the database collation; on the
    // musl image `en_US.utf8` compares bytes, as `str` does here. The id
    // breaks ties between equal headwords.
    let entries = &dict.entries;
    let mut by_headword: Vec<u32> = (0..entries.len()).map(pos).collect();
    by_headword.sort_by(|&a, &b| {
        let (a, b) = (&entries[a as usize], &entries[b as usize]);
        a.headword_kin.cmp(&b.headword_kin).then(a.id.cmp(&b.id))
    });
    for &i in &by_headword {
        w.number(i);
    }
    let string = |k: u32| {
        let start = (k as usize).checked_sub(1).map_or(0, |j| w.ends[j]);
        &w.strings[start..w.ends[k as usize]]
    };
    let term_order = sort_terms(&records, &ranks(&by_headword), string);
    for &k in &term_order {
        w.number(k);
    }

    let postings = invert(sets.sets().chain(synonym_sets.sets()));
    let mut text = String::from(if form == Form::Two { HEAD_2 } else { HEAD });
    text.push_str(&w.numbers);
    text.push(END);
    match form {
        Form::Two => sets
            .trigrams
            .iter()
            .for_each(|&t| push_trigram(&mut text, t)),
        Form::Three => push_postings(&mut text, &postings),
    }
    text.push(END);
    let start = text.len();
    text.push_str(&w.strings);
    let bounds = std::iter::once(start)
        .chain(w.ends.iter().map(|end| start + end))
        .map(pos)
        .collect();
    let domains = dict
        .domains
        .iter()
        .map(|d| Domain {
            id: d.id,
            name: d.name.clone(),
        })
        .collect();
    Parts {
        text,
        domains,
        bounds,
        records,
        postings,
        by_headword,
        term_order,
    }
}
