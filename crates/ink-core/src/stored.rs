//! The stored form of an [`Index`]: the normalized entries and domains as
//! compact JSON arrays (no field names, no source fields that the site does
//! not use), and the trigram sets that [`Index::new`] computed. The seed
//! writes it to D1; the Worker reads it back once per isolate, in the CPU
//! time of a request, so reading it must be cheap: it skips the trigram
//! extraction, which is the larger part of [`Index::new`].

use serde::{Deserialize, Serialize};

use crate::dictionary::{Dictionary, Domain, Entry, LoadError, LoadProblem};
use crate::index::{Fields, Index, pos};
use crate::trigram::Trigram;

/// The version of the layout below. A reader refuses any other number.
const FORMAT: u32 = 1;

/// The 64 characters that write 6 bits each (the base64 alphabet).
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// One domain: `[id, name]`.
type StoredDomain = (u32, String);

/// One entry: `[id, entry_id, headword_kin, pronunciation, synonym_kin,
/// english_terms, french_terms, definition_kin, source_page, source_year,
/// domain_id, [headword, english, french trigram counts]]`.
type StoredEntry = (
    u32,
    String,
    String,
    Option<String>,
    Option<String>,
    Vec<String>,
    Vec<String>,
    String,
    Option<i32>,
    Option<i32>,
    u32,
    [u32; 3],
);

/// The whole stored text. `trigrams` holds every trigram of every field in
/// entry order, each as 4 characters of [`DIGITS`] (24 bits, high first).
#[derive(Serialize, Deserialize)]
struct Stored {
    format: u32,
    domains: Vec<StoredDomain>,
    entries: Vec<StoredEntry>,
    trigrams: String,
}

fn invalid(rule: &'static str) -> LoadError {
    LoadError(LoadProblem::Stored(rule))
}

/// The value of one character of [`DIGITS`].
fn digit(c: u8) -> Option<u32> {
    let v = match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(u32::from(v))
}

fn decode(text: &str) -> Result<Vec<Trigram>, LoadError> {
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return Err(invalid("the trigram text is cut"));
    }
    let (quads, _) = bytes.as_chunks::<4>();
    quads
        .iter()
        .map(|c| {
            c.iter()
                .try_fold(0, |acc, &d| Some(acc << 6 | digit(d)?))
                .ok_or_else(|| invalid("the trigram text has a wrong character"))
        })
        .collect()
}

impl Index {
    /// The stored form: one line of JSON, the same text for the same index.
    ///
    /// ```
    /// # let json = r#"[{"entry_id":"x-1","headword_kin":"Mudasobwa",
    /// #   "english_terms":["Computer"],"french_terms":[],
    /// #   "domain":"Isakazamakuru.","definition_kin":"d"}]"#;
    /// let index = ink_core::Index::new(ink_core::Dictionary::from_json(json)?);
    /// let again = ink_core::Index::from_stored_json(&index.to_stored_json())?;
    /// assert_eq!(again.dictionary(), index.dictionary());
    /// assert_eq!(again.search("computr", &Default::default()).total, 1);
    /// # Ok::<(), ink_core::LoadError>(())
    /// ```
    pub fn to_stored_json(&self) -> String {
        let count = |r: &std::ops::Range<u32>| r.end - r.start;
        let dict = &self.dictionary;
        let mut trigrams = String::with_capacity(self.trigrams.len() * 4);
        for &t in &self.trigrams {
            for shift in [18, 12, 6, 0] {
                trigrams.push(char::from(DIGITS[(t >> shift & 63) as usize]));
            }
        }
        let stored = Stored {
            format: FORMAT,
            domains: dict
                .domains
                .iter()
                .map(|d| (d.id, d.name.clone()))
                .collect(),
            entries: dict
                .entries
                .iter()
                .zip(&self.fields)
                .map(|(e, f)| {
                    (
                        e.id,
                        e.entry_id.clone(),
                        e.headword_kin.clone(),
                        e.pronunciation.clone(),
                        e.synonym_kin.clone(),
                        e.english_terms.clone(),
                        e.french_terms.clone(),
                        e.definition_kin.clone(),
                        e.source_page,
                        e.source_year,
                        e.domain_id,
                        [count(&f.headword), count(&f.english), count(&f.french)],
                    )
                })
                .collect(),
            trigrams,
        };
        // Strings, numbers and arrays only: serialization cannot fail.
        serde_json::to_string(&stored).unwrap_or_default()
    }

    /// Reads the text of [`Index::to_stored_json`].
    ///
    /// # Errors
    ///
    /// [`LoadError`] when the text is not JSON of this layout (a cut text
    /// is not), when its format is not this version, when the domain ids are
    /// not 1, 2, 3 …, when the entry ids do not grow, when an entry names a
    /// domain that is not in the list, or when the trigram counts do not
    /// fit the trigram text or a set is not sorted and unique.
    pub fn from_stored_json(json: &str) -> Result<Self, LoadError> {
        let stored: Stored =
            serde_json::from_str(json).map_err(|e| LoadError(LoadProblem::Json(e)))?;
        if stored.format != FORMAT {
            return Err(invalid("unknown format"));
        }
        let domains: Vec<Domain> = stored
            .domains
            .into_iter()
            .map(|(id, name)| Domain { id, name })
            .collect();
        if !(1u32..).zip(&domains).all(|(id, d)| d.id == id) {
            return Err(invalid("domain ids are not 1, 2, 3 …"));
        }
        let trigrams = decode(&stored.trigrams)?;
        let mut entries = Vec::with_capacity(stored.entries.len());
        let mut fields = Vec::with_capacity(stored.entries.len());
        let mut next = 0u32;
        let mut range = |count: u32| -> Result<std::ops::Range<u32>, LoadError> {
            let start = next;
            next = start
                .checked_add(count)
                .filter(|&end| end as usize <= trigrams.len())
                .ok_or_else(|| invalid("the trigram counts do not fit"))?;
            let set = &trigrams[start as usize..next as usize];
            if !set.windows(2).all(|w| w[0] < w[1]) {
                return Err(invalid("a trigram set is not sorted and unique"));
            }
            Ok(start..next)
        };
        let mut last_id = 0;
        for e in stored.entries {
            if e.0 <= last_id {
                return Err(invalid("entry ids do not grow"));
            }
            if !usize::try_from(e.10).is_ok_and(|id| (1..=domains.len()).contains(&id)) {
                return Err(invalid("an entry names an unknown domain"));
            }
            last_id = e.0;
            let [h, en, fr] = e.11;
            fields.push(Fields {
                headword: range(h)?,
                english: range(en)?,
                french: range(fr)?,
            });
            entries.push(Entry {
                id: e.0,
                entry_id: e.1,
                headword_kin: e.2,
                pronunciation: e.3,
                synonym_kin: e.4,
                english_terms: e.5,
                french_terms: e.6,
                definition_kin: e.7,
                source_page: e.8,
                source_year: e.9,
                domain_id: e.10,
            });
        }
        if next != pos(trigrams.len()) {
            return Err(invalid("the trigram counts do not fit"));
        }
        let dictionary = Dictionary { entries, domains };
        Ok(Self::with_trigrams(dictionary, trigrams, fields))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

    #[test]
    fn the_stored_index_equals_the_built_index() {
        let Ok(dict) = Dictionary::from_json(DICTIONARY) else {
            panic!("the dictionary loads");
        };
        let built = Index::new(dict);
        let Ok(read) = Index::from_stored_json(&built.to_stored_json()) else {
            panic!("the stored form reads back");
        };
        assert_eq!(read.dictionary, built.dictionary);
        assert_eq!(read.trigrams, built.trigrams);
        assert_eq!(read.fields, built.fields);
        assert_eq!(read.rank, built.rank);
        assert_eq!(read.by_headword, built.by_headword);
        assert_eq!(read.first_lower, built.first_lower);
        assert_eq!(read.terms(), built.terms());
    }

    #[test]
    fn digits_round_trip() {
        for c in DIGITS {
            assert_eq!(digit(*c).map(|v| DIGITS[v as usize]), Some(*c));
        }
        assert_eq!(digit(b'='), None);
        assert!(decode("AAA").is_err());
        assert_eq!(decode("////").ok(), Some(vec![0xFF_FFFF]));
    }
}
