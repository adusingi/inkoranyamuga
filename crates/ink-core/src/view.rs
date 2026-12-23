//! Entries as views into the text of an [`Index`](crate::Index): the field
//! names of [`Entry`], with `&str` for each string, and no allocation.

use std::fmt;

use serde::ser::{Serialize, SerializeSeq, Serializer};

use crate::dictionary::Entry;

/// One entry of an [`Index`](crate::Index); the fields are those of
/// [`Entry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryView<'a> {
    /// The row id of production: the position in the JSON file, from 1.
    pub id: u32,
    /// The public id, for example `rcha-it-000001`.
    pub entry_id: &'a str,
    /// The Kinyarwanda headword.
    pub headword_kin: &'a str,
    /// The pronunciation; `None` when the source has none.
    pub pronunciation: Option<&'a str>,
    /// A Kinyarwanda synonym; `None` when the source has none.
    pub synonym_kin: Option<&'a str>,
    /// The English terms, in source order.
    pub english_terms: Terms<'a>,
    /// The French terms, in source order.
    pub french_terms: Terms<'a>,
    /// The Kinyarwanda definition.
    pub definition_kin: &'a str,
    /// The page of the publication.
    pub source_page: Option<i32>,
    /// The year of the publication.
    pub source_year: Option<i32>,
    /// The id of the entry's [`Domain`](crate::Domain).
    pub domain_id: u32,
}

impl<'a> EntryView<'a> {
    /// The synonyms of `synonym_kin`, each alone and without its
    /// pronunciation: "Impuza (impuûza). Inkomatanyanzira
    /// (inkomatanyanzira)." gives "Impuza" and "Inkomatanyanzira". The
    /// search finds each one like the headword.
    pub fn synonyms(&self) -> impl Iterator<Item = &'a str> + 'a {
        self.synonym_kin
            .into_iter()
            .flat_map(crate::synonym::synonyms)
    }

    /// The same entry as an owned [`Entry`].
    pub fn to_entry(&self) -> Entry {
        let owned = |terms: Terms<'_>| terms.iter().map(str::to_owned).collect();
        Entry {
            id: self.id,
            entry_id: self.entry_id.to_owned(),
            headword_kin: self.headword_kin.to_owned(),
            pronunciation: self.pronunciation.map(str::to_owned),
            synonym_kin: self.synonym_kin.map(str::to_owned),
            english_terms: owned(self.english_terms),
            french_terms: owned(self.french_terms),
            definition_kin: self.definition_kin.to_owned(),
            source_page: self.source_page,
            source_year: self.source_year,
            domain_id: self.domain_id,
        }
    }
}

/// A list of terms: consecutive strings of the index text.
///
/// ```
/// # let json = r#"[{"entry_id":"x-1","headword_kin":"Mudasobwa",
/// #   "english_terms":["Computer","PC"],"french_terms":[],
/// #   "domain":"Isakazamakuru.","definition_kin":"d"}]"#;
/// let index = ink_core::Index::new(ink_core::Dictionary::from_json(json)?);
/// let entry = index.entries().next().expect("one entry");
/// let terms: Vec<&str> = entry.english_terms.iter().collect();
/// assert_eq!(terms, ["Computer", "PC"]);
/// assert_eq!(entry.english_terms.get(1), Some("PC"));
/// # Ok::<(), ink_core::LoadError>(())
/// ```
#[derive(Clone, Copy)]
pub struct Terms<'a> {
    text: &'a str,
    /// The start of each term, then the end of the last: one more than
    /// the number of terms. The index checked each one at load.
    bounds: &'a [u32],
}

impl<'a> Terms<'a> {
    /// The terms whose bounds are `bounds` in `text`.
    pub(crate) fn new(text: &'a str, bounds: &'a [u32]) -> Self {
        Self { text, bounds }
    }

    /// The number of terms.
    pub fn len(&self) -> usize {
        self.bounds.len().saturating_sub(1)
    }

    /// True when there is no term.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The term at a position.
    pub fn get(&self, i: usize) -> Option<&'a str> {
        let (&start, &end) = (self.bounds.get(i)?, self.bounds.get(i + 1)?);
        // The index checked every bound at load, so this never gives "".
        Some(
            self.text
                .get(start as usize..end as usize)
                .unwrap_or_default(),
        )
    }

    /// The terms in order.
    pub fn iter(&self) -> TermsIter<'a> {
        TermsIter {
            terms: *self,
            next: 0,
        }
    }
}

impl<'a> IntoIterator for Terms<'a> {
    type Item = &'a str;
    type IntoIter = TermsIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The iterator of [`Terms`].
#[derive(Debug, Clone)]
pub struct TermsIter<'a> {
    terms: Terms<'a>,
    next: usize,
}

impl<'a> Iterator for TermsIter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let term = self.terms.get(self.next)?;
        self.next += 1;
        Some(term)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.terms.len().saturating_sub(self.next);
        (left, Some(left))
    }
}

impl ExactSizeIterator for TermsIter<'_> {}

impl PartialEq for Terms<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl Eq for Terms<'_> {}

impl fmt::Debug for Terms<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// A JSON array of strings, as `Vec<String>` writes it.
impl Serialize for Terms<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for term in self.iter() {
            seq.serialize_element(term)?;
        }
        seq.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terms_read_their_bounds() {
        let text = "xComputerPCy";
        let terms = Terms::new(text, &[1, 9, 11]);
        assert_eq!((terms.len(), terms.is_empty()), (2, false));
        assert_eq!(terms.iter().collect::<Vec<_>>(), ["Computer", "PC"]);
        assert_eq!(terms.get(2), None);
        assert_eq!(
            serde_json::to_string(&terms).ok().as_deref(),
            Some(r#"["Computer","PC"]"#)
        );
        assert_eq!(format!("{terms:?}"), r#"["Computer", "PC"]"#);
        let none = Terms::new(text, &[4]);
        assert!(none.is_empty() && none.iter().next().is_none());
        assert_eq!(Terms::new(text, &[]).len(), 0);
        assert_eq!(Terms::new("PC", &[0, 2]), Terms::new(text, &[9, 11]));
    }
}
