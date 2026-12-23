//! The inputs and outputs of the tools. Their doc comments are the field
//! descriptions that every interface shows to agents.

use ink_core::{EntryView, Index};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Input of `search_terms`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchInput {
    /// Text to find in the Kinyarwanda headwords and in the English and
    /// French terms (any of the three languages; partial words and small
    /// spelling mistakes still match; an entry with exactly this term comes
    /// first). Leave it out to list entries in
    /// Kinyarwanda alphabetical order.
    #[serde(default)]
    #[schemars(length(max = 200))]
    pub q: Option<String>,
    /// Only entries of this domain: a name exactly as `list_domains` gives
    /// it. An unknown name gives no results.
    #[serde(default)]
    pub domain: Option<String>,
    /// Only headwords that start with this letter (A to Z). Used only
    /// without `q`.
    #[serde(default)]
    #[schemars(length(min = 1, max = 1))]
    pub letter: Option<String>,
    /// The page, from 1 (default 1).
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub page: Option<u32>,
    /// Results per page (default 20). The maximum is 20 without an API key
    /// and 100 with one; a larger value is reduced to the maximum.
    #[serde(default)]
    #[schemars(range(min = 1, max = 100))]
    pub limit: Option<u32>,
}

/// Input of `get_term`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetInput {
    /// The `entry_id` of the entry, for example `rcha-it-000988`.
    pub id: String,
}

/// No input.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoInput {}

/// Input of `translate_term`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TranslateInput {
    /// An English or French term, for example `computer` or `ordinateur`.
    #[schemars(length(min = 1, max = 200))]
    pub term: String,
}

/// One entry of the glossary.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Term {
    /// The stable id of the entry; `get_term` reads it.
    pub entry_id: String,
    /// The Kinyarwanda term.
    pub headword_kin: String,
    /// How the Kinyarwanda term is pronounced, with tone marks.
    pub pronunciation: Option<String>,
    /// Another Kinyarwanda term with the same meaning.
    pub synonym_kin: Option<String>,
    /// The English equivalents.
    pub english_terms: Vec<String>,
    /// The French equivalents.
    pub french_terms: Vec<String>,
    /// The definition, in Kinyarwanda.
    pub definition_kin: String,
    /// The page of the entry in the source book.
    pub source_page: Option<i32>,
    /// The year of the source book.
    pub source_year: Option<i32>,
    /// The domain (subject area), in Kinyarwanda.
    pub domain_name: Option<String>,
}

impl Term {
    /// The output form of an entry of `index`.
    pub(crate) fn of(index: &Index, entry: &EntryView<'_>) -> Self {
        let owned = |terms: ink_core::Terms<'_>| terms.iter().map(str::to_owned).collect();
        Self {
            entry_id: entry.entry_id.to_owned(),
            headword_kin: entry.headword_kin.to_owned(),
            pronunciation: entry.pronunciation.map(str::to_owned),
            synonym_kin: entry.synonym_kin.map(str::to_owned),
            english_terms: owned(entry.english_terms),
            french_terms: owned(entry.french_terms),
            definition_kin: entry.definition_kin.to_owned(),
            source_page: entry.source_page,
            source_year: entry.source_year,
            domain_name: index.domain(entry.domain_id).map(|d| d.name.clone()),
        }
    }
}

/// One result of `search_terms`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchHit {
    /// The entry.
    #[serde(flatten)]
    pub term: Term,
    /// How similar the entry is to `q`, from 0 to 1; only when `q` was
    /// given. An entry that has exactly `q` as a term comes first, also
    /// when its score is lower than that of the next result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
}

/// The result of `search_terms`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchPage {
    /// The entries of this page: first the entries that have exactly `q`
    /// as a term, then the others, most similar first; in Kinyarwanda
    /// alphabetical order without `q`. They are similar terms, not
    /// translations.
    pub results: Vec<SearchHit>,
    /// The number of results on all pages; 0 means that no entry matches.
    pub total: u64,
    /// The page that was used.
    pub page: u64,
    /// The page size that was used: the `limit` asked for, reduced to
    /// `max_limit`.
    pub limit: u32,
    /// The largest page size for this caller: 20 without an API key, 100
    /// with one.
    pub max_limit: u32,
}

/// One domain.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Domain {
    /// The id of the domain.
    pub id: u32,
    /// The name, in Kinyarwanda; `search_terms` filters on it.
    pub name: String,
}

/// The result of `list_domains`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DomainList {
    /// Every domain, by name.
    pub domains: Vec<Domain>,
}

/// The result of `translate_term`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Translation {
    /// The term that was asked for.
    pub term: String,
    /// Every entry with exactly this English or French term; empty when
    /// none has it.
    pub matches: Vec<Term>,
    /// Only when `matches` is empty: says that no entry has exactly this
    /// term, and that `search_terms` finds similar ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
