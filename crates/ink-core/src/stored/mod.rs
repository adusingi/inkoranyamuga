//! The stored form of an [`Index`]: the text that the seed writes to D1
//! and that the Worker reads back once per isolate, in the CPU time of a
//! request. The index keeps this text and reads its strings in place, so
//! reading it allocates one table for each kind of position, not one
//! string for each term or entry.
//!
//! The text is `ink-index/2|<numbers>|<trigrams>|<strings>`:
//!
//! - `<numbers>`: varints (see `codec.rs`), in this order: the number of
//!   domains and of entries; for each domain its id and the byte length of
//!   its name; for each entry its id, domain id, source page and year
//!   (0 for none, else the zigzag code + 1), the byte lengths of its
//!   `entry_id` and headword, of its pronunciation and synonym (0 for
//!   none, else length + 1), the number of English terms and their
//!   lengths, the same for French, the length of the definition, and the
//!   number of trigrams of its headword, English and French field; then the
//!   entry positions in headword order; then the string numbers of all
//!   English and French terms in the order of `translate` (see
//!   `translate.rs`).
//! - `<trigrams>`: every trigram set in entry order, 4 digits each.
//! - `<strings>`: the domain names, then the strings of each entry in the
//!   order above, one after the other, to the end of the text.

mod order;
mod read;
mod write;

pub(crate) use read::read;
pub(crate) use write::write;

use crate::dictionary::LoadError;
use crate::index::Index;

/// The start of every stored text; a reader refuses any other.
const HEAD: &str = "ink-index/2|";

/// The end of the numbers and of the trigrams. No digit is `|`.
const END: char = '|';

impl Index {
    /// The stored form: the same text for the same dictionary.
    ///
    /// ```
    /// # let json = r#"[{"entry_id":"x-1","headword_kin":"Mudasobwa",
    /// #   "english_terms":["Computer"],"french_terms":[],
    /// #   "domain":"Isakazamakuru.","definition_kin":"d"}]"#;
    /// let index = ink_core::Index::new(ink_core::Dictionary::from_json(json)?);
    /// let again = ink_core::Index::from_stored(index.to_stored())?;
    /// assert!(again.entries().eq(index.entries()));
    /// assert_eq!(again.search("computr", &ink_core::SearchOptions::new(ink_core::Order::Similarity)).total, 1);
    /// # Ok::<(), ink_core::LoadError>(())
    /// ```
    pub fn to_stored(&self) -> String {
        self.parts.text.clone()
    }

    /// Reads the text of [`Index::to_stored`] and keeps it.
    ///
    /// Every rule of the text is checked here, once, so that later reads
    /// cannot fail: a cut, mixed or damaged text is refused, never read
    /// wrongly.
    ///
    /// # Errors
    ///
    /// [`LoadError`] when the text is longer than 4 GiB (positions are
    /// `u32`), when the text does not start with the head of this
    /// format, when a number is not a varint or does not fit, when a
    /// string does not end inside the text on a character boundary or the
    /// strings do not end exactly at the end of the text, when the domain
    /// ids are not 1, 2, 3 …, when the entry ids do not grow, when an entry
    /// names a domain that is not in the list, when the trigram counts do
    /// not fit the trigram text or a set is not sorted and unique, when
    /// the headword order is not the order of the headwords, or when the
    /// term order does not have each term once. (The order of the terms is
    /// checked at the first [`Index::translate`], which is not in the CPU
    /// time of the first search.)
    pub fn from_stored(text: String) -> Result<Self, LoadError> {
        read(text).map(Self::from_parts)
    }
}

#[cfg(test)]
mod tests;
