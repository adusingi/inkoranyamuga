//! The synonyms of the search: each synonym of an entry is found like its
//! headword.
//!
//! The `synonym_kin` text of an entry holds one or more synonyms with their
//! pronunciations ("Imbonwa (imbonwâ)."); [`synonyms`] gives each synonym
//! alone. Each one gets its own trigram set, and the headword similarity of
//! the entry is the best of its headword and its synonyms. An entry without
//! a synonym keeps its score, so the order of the other results stays.
//!
//! The seed makes the sets: they are fields of the inverted index of the
//! stored form (`Postings` in `index.rs`, stored form 3 since ticket 22), so
//! a first search does not make them.

use crate::index::{Index, SYNONYM};
use crate::translate::has_key;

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

impl Index {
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
