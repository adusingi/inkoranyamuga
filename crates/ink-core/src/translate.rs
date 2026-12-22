//! `translate`: from an English or French term to the Kinyarwanda entries.

use crate::dictionary::Entry;
use crate::index::{Index, term_key};

impl Index {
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
    pub fn translate(&self, term: &str) -> Vec<&Entry> {
        let key = term_key(term);
        let start = self
            .terms
            .partition_point(|(k, _)| k.as_str() < key.as_str());
        let mut found: Vec<&Entry> = Vec::new();
        for (k, i) in &self.terms[start..] {
            if *k != key {
                break;
            }
            let entry = self.entry(*i);
            // Sorted by headword order, so a repeat is next to its twin.
            if found.last().is_none_or(|last| last.id != entry.id) {
                found.push(entry);
            }
        }
        found
    }
}
