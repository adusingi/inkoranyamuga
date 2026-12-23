//! The synonyms of the search: each synonym of an entry is found like its
//! headword.
//!
//! The `synonym_kin` text of an entry holds one or more synonyms with their
//! pronunciations ("Imbonwa (imbonwâ)."); [`synonyms`] gives each synonym
//! alone. Each one gets its own trigram set, and the headword similarity of
//! the entry is the best of its headword and its synonyms. An entry without
//! a synonym keeps its score, so the order of the other results stays.
//!
//! The sets are not in the stored form: the form stays the one that the
//! Worker before ticket 18 reads. They are made at the first search of an
//! index, from about 310 synonym texts.

use std::ops::Range;

use crate::index::{Index, SYNONYM, pos};
use crate::translate::has_key;
use crate::trigram::{Trigram, extract};

/// The Kinyarwanda synonyms of a `synonym_kin` text, each without its
/// pronunciation in brackets: "Pake (paâke)" gives "Pake". The book ends a
/// synonym with `;`, `,`, or a full stop after its pronunciation
/// ("Impuza (impuûza). Inkomatanyanzira (inkomatanyanzira).").
/// Brackets inside a word ("mu(ri)") belong to the synonym; a pronunciation
/// without its closing bracket ends at the next `;`.
pub(crate) fn synonyms(raw: &str) -> impl Iterator<Item = &str> {
    let mut rest = raw;
    std::iter::from_fn(move || {
        loop {
            rest = rest
                .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ';' | ',' | '.'));
            if rest.is_empty() {
                return None;
            }
            let (name, after) = split_synonym(rest);
            rest = after;
            let name = name.trim().trim_end_matches('.').trim_end();
            if !name.is_empty() {
                return Some(name);
            }
        }
    })
}

/// The first synonym of `text` (with no separator before it) and the text
/// after it and its pronunciation.
fn split_synonym(text: &str) -> (&str, &str) {
    let mut chars = text.char_indices().peekable();
    let mut before: Option<char> = None;
    while let Some((i, c)) = chars.next() {
        let end_of_name = match c {
            ';' | ',' => true,
            '.' => chars.peek().is_none_or(|&(_, n)| n.is_whitespace()),
            '(' => !before.is_some_and(char::is_alphanumeric),
            _ => false,
        };
        if end_of_name {
            let after = if c == '(' {
                skip_group(&text[i..])
            } else {
                &text[i..]
            };
            return (&text[..i], after);
        }
        before = Some(c);
    }
    (text, "")
}

/// `text` (which starts with `(`) after its bracket group; brackets inside
/// count, and a `;` ends a group that has no closing bracket.
fn skip_group(text: &str) -> &str {
    let mut depth = 0usize;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ';' => return &text[i..],
            _ => {}
        }
        if depth == 0 {
            return &text[i + c.len_utf8()..];
        }
    }
    ""
}

/// The trigram sets of all synonyms.
#[derive(Debug, Default)]
pub(crate) struct SynonymSets {
    /// All sets, one after the other.
    trigrams: Vec<Trigram>,
    /// The range in `trigrams` of each synonym.
    sets: Vec<Range<u32>>,
    /// For each entry position: its range in `sets` (empty for most).
    of_entry: Vec<Range<u32>>,
}

impl SynonymSets {
    /// The trigram sets of the synonyms of the entry at position `i`.
    pub(crate) fn of(&self, i: u32) -> impl Iterator<Item = &[Trigram]> + '_ {
        let range = self.of_entry.get(i as usize).cloned().unwrap_or_default();
        let sets = self.sets.get(range.start as usize..range.end as usize);
        sets.unwrap_or_default().iter().map(|r| {
            self.trigrams
                .get(r.start as usize..r.end as usize)
                .unwrap_or_default()
        })
    }
}

impl Index {
    /// The synonym sets, made at the first call.
    pub(crate) fn synonym_sets(&self) -> &SynonymSets {
        self.synonym_sets.get_or_init(|| {
            let mut out = SynonymSets::default();
            let mut scratch = Vec::new();
            for r in &self.parts.records {
                let start = pos(out.sets.len());
                if r.has_synonym {
                    for synonym in synonyms(self.string(r.first + SYNONYM)) {
                        extract(synonym, &mut scratch);
                        let first = pos(out.trigrams.len());
                        out.trigrams.extend_from_slice(&scratch);
                        out.sets.push(first..pos(out.trigrams.len()));
                    }
                }
                out.of_entry.push(start..pos(out.sets.len()));
            }
            out
        })
    }

    /// True when a synonym of the entry at position `i` has the key `key`.
    pub(crate) fn has_synonym_key(&self, i: u32, key: &str) -> bool {
        self.parts.records.get(i as usize).is_some_and(|r| {
            r.has_synonym && synonyms(self.string(r.first + SYNONYM)).any(|s| has_key(s, key))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::synonyms;

    #[test]
    fn synonyms_without_their_pronunciation() {
        let all = |raw| synonyms(raw).collect::<Vec<_>>();
        assert_eq!(all("Pake (paâke)"), ["Pake"]);
        assert_eq!(all("Ekuteri."), ["Ekuteri"]);
        assert_eq!(
            all("Imbarutso (imbârutso); buto yo kwatsa (buto yô kwaatsa), incanyi (incâanyi)."),
            ["Imbarutso", "buto yo kwatsa", "incanyi"]
        );
        assert_eq!(
            all("Isi baringa ((isî bariînga); ihuzanzira"),
            ["Isi baringa", "ihuzanzira"]
        );
        assert!(all("(indeebero nkôranabûhaânga).").is_empty());
        assert_eq!(
            all("Impuza (impuûza). Inkomatanyanzira (inkomatanyanzira)."),
            ["Impuza", "Inkomatanyanzira"]
        );
        assert_eq!(all("Kubika mu(ri) (kubîika mu(rî))."), ["Kubika mu(ri)"]);
        assert_eq!(all("Urubuga 2.0 (urubûga 2.0)."), ["Urubuga 2.0"]);
        assert_eq!(all("Umuryango (umuryaango (W3C)"), ["Umuryango"]);
        assert_eq!(
            all("Indangarubuga ya murandasi, (indâangarûbuga ya mûraandasî)."),
            ["Indangarubuga ya murandasi"]
        );
    }
}
