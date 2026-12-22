//! The dictionary: raw JSON entries (`data/dictionary.json`) to normalized
//! entries and domains, by the rules of `scripts/seed.ts`.

use std::fmt;

use serde::Deserialize;

use crate::domains::{js_sort, normalize_domain};

/// One domain (subject field) of the dictionary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Domain {
    /// The id that production gives: 1 to 19 in the order of the sorted names.
    pub id: u32,
    /// The normalized name, for example `Ikoranabuhanga rya mudasobwa`.
    pub name: String,
}

/// One dictionary entry, with the fields of the `entries` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The row id of production: the position in the JSON file, from 1.
    pub id: u32,
    /// The public id, for example `rcha-it-000001`.
    pub entry_id: String,
    /// The Kinyarwanda headword.
    pub headword_kin: String,
    /// The pronunciation; `None` when the source has none.
    pub pronunciation: Option<String>,
    /// A Kinyarwanda synonym; `None` when the source has none.
    pub synonym_kin: Option<String>,
    /// The English terms, in source order.
    pub english_terms: Vec<String>,
    /// The French terms, in source order.
    pub french_terms: Vec<String>,
    /// The Kinyarwanda definition.
    pub definition_kin: String,
    /// The page of the publication.
    pub source_page: Option<i32>,
    /// The year of the publication.
    pub source_year: Option<i32>,
    /// The id of the entry's [`Domain`].
    pub domain_id: u32,
}

/// All entries and domains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dictionary {
    /// The entries in source order; `entries[i].id == i + 1` unless the
    /// source repeats an `entry_id` (see [`Dictionary::from_json`]).
    pub entries: Vec<Entry>,
    /// The domains in id order; `domains[i].id == i + 1`.
    pub domains: Vec<Domain>,
}

/// The JSON is not an array of dictionary entries, or the text is not a
/// valid stored form (see [`Index::to_stored`](crate::Index::to_stored)).
#[derive(Debug)]
pub struct LoadError(pub(crate) LoadProblem);

/// What [`LoadError`] found.
#[derive(Debug)]
pub(crate) enum LoadProblem {
    /// The text is not JSON of the expected shape.
    Json(serde_json::Error),
    /// The stored form breaks one of its rules.
    Stored(&'static str),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            LoadProblem::Json(e) => write!(f, "invalid dictionary JSON: {e}"),
            LoadProblem::Stored(rule) => write!(f, "invalid stored dictionary: {rule}"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.0 {
            LoadProblem::Json(e) => Some(e),
            LoadProblem::Stored(_) => None,
        }
    }
}

/// One element of `data/dictionary.json`; other fields are ignored.
#[derive(Deserialize)]
struct RawEntry {
    entry_id: String,
    headword_kin: String,
    #[serde(default)]
    pronunciation_kin: Option<String>,
    #[serde(default)]
    synonym_kin: Option<String>,
    english_terms: Vec<String>,
    french_terms: Vec<String>,
    domain: String,
    definition_kin: String,
    #[serde(default)]
    source_page: Option<i32>,
    #[serde(default)]
    source_year: Option<i32>,
}

/// `value || null` of JavaScript for an optional string.
fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|s| !s.is_empty())
}

impl Dictionary {
    /// Reads the JSON array of `data/dictionary.json`.
    ///
    /// The seed inserts the entries in file order into a `SERIAL` table with
    /// `ON CONFLICT (entry_id) DO NOTHING`; a skipped row still uses its
    /// number. So an entry's id is its position in the file, from 1, and a
    /// repeated `entry_id` keeps only its first entry.
    ///
    /// # Errors
    ///
    /// [`LoadError`] when the JSON does not have the shape of the file.
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        let raw: Vec<RawEntry> =
            serde_json::from_str(json).map_err(|e| LoadError(LoadProblem::Json(e)))?;

        let mut names: Vec<String> = raw.iter().map(|e| normalize_domain(&e.domain)).collect();
        js_sort(&mut names);
        names.dedup();
        let domains: Vec<Domain> = (1u32..)
            .zip(names)
            .map(|(id, name)| Domain { id, name })
            .collect();

        let mut seen = std::collections::HashSet::new();
        let mut entries = Vec::with_capacity(raw.len());
        for (id, e) in (1u32..).zip(raw) {
            if !seen.insert(e.entry_id.clone()) {
                continue;
            }
            let name = normalize_domain(&e.domain);
            // Every normalized name is in `domains`: it was built from them.
            let domain_id = domains.iter().find(|d| d.name == name).map_or(0, |d| d.id);
            entries.push(Entry {
                id,
                entry_id: e.entry_id,
                headword_kin: e.headword_kin,
                pronunciation: non_empty(e.pronunciation_kin),
                synonym_kin: non_empty(e.synonym_kin),
                english_terms: e.english_terms,
                french_terms: e.french_terms,
                definition_kin: e.definition_kin,
                source_page: e.source_page,
                source_year: e.source_year,
                domain_id,
            });
        }
        Ok(Self { entries, domains })
    }

    /// The domain with this id.
    pub fn domain(&self, id: u32) -> Option<&Domain> {
        self.domains.iter().find(|d| d.id == id)
    }
}
