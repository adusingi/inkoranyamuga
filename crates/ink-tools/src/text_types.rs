//! The inputs and outputs of `find_terms`, `check_translation` and
//! `suggest_terms`. Their doc comments are the field descriptions that
//! every interface shows to agents.

use ink_core::{Found, Index};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::types::Term;

/// Input of `find_terms`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FindInput {
    /// An English or French text, at most 2,000 characters.
    #[schemars(length(min = 1, max = 2000))]
    pub text: String,
}

/// Input of `check_translation`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckInput {
    /// The English or French text, at most 2,000 characters.
    #[schemars(length(min = 1, max = 2000))]
    pub source: String,
    /// Its Kinyarwanda translation, at most 2,000 characters.
    #[schemars(length(min = 1, max = 2000))]
    pub translation: String,
}

/// Input of `suggest_terms`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SuggestInput {
    /// The beginning of a word in Kinyarwanda, English or French: at least
    /// 2 characters.
    #[schemars(length(min = 2, max = 200))]
    pub prefix: String,
    /// The most suggestions, from 1 to 10 (default 10); a larger value is
    /// reduced to 10.
    #[serde(default)]
    #[schemars(range(min = 1, max = 10))]
    pub limit: Option<u32>,
}

/// A language of the glossary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// A headword or a synonym.
    Kinyarwanda,
    /// An English term.
    English,
    /// A French term.
    French,
}

impl From<ink_core::Language> for Language {
    fn from(language: ink_core::Language) -> Self {
        match language {
            ink_core::Language::Kinyarwanda => Self::Kinyarwanda,
            ink_core::Language::English => Self::English,
            ink_core::Language::French => Self::French,
        }
    }
}

/// One glossary term of a text.
#[derive(Debug, Serialize, JsonSchema)]
pub struct FoundTerm {
    /// The words of the text that matched, as they stand there; each form
    /// once.
    pub found: Vec<String>,
    /// The term, as the glossary writes it.
    pub term: String,
    /// The languages that have this term: english, french or both.
    pub languages: Vec<Language>,
    /// How many times the text has the term.
    pub count: u32,
    /// True when a form matched as a plural of the last word
    /// ("passwords" for "password").
    pub plural: bool,
    /// Every entry with this term, as `get_term` gives it: the Kinyarwanda
    /// headword, its definition and the page in the source book.
    pub entries: Vec<Term>,
}

impl FoundTerm {
    pub(crate) fn of(index: &Index, found: &Found<'_, '_>) -> Self {
        Self {
            found: found.forms.iter().map(|s| (*s).to_owned()).collect(),
            term: found.term.to_owned(),
            languages: found.languages.iter().map(|&l| l.into()).collect(),
            count: u32::try_from(found.count).unwrap_or(u32::MAX),
            plural: found.plural,
            entries: found.entries.iter().map(|e| Term::of(index, e)).collect(),
        }
    }
}

/// The result of `find_terms`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct FoundTerms {
    /// The glossary terms of the text, in the order of the text; at most
    /// 50.
    pub terms: Vec<FoundTerm>,
    /// The number of different terms in the text; above 50, `terms` has
    /// the first 50.
    pub total: u32,
    /// When `terms` is empty or cut at 50: what that means.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Whether a translation has a headword of the term.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// The translation has one of `headwords` as whole words.
    Used,
    /// The translation has none of `headwords` in this exact form. This is
    /// not a proof of a mistake.
    NotFound,
}

/// One glossary term of the source, and what the translation has of it.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CheckedTerm {
    /// The term in the source, as `find_terms` gives it.
    #[serde(flatten)]
    pub term: FoundTerm,
    /// The Kinyarwanda forms that count: the headword and the synonyms of
    /// each entry.
    pub headwords: Vec<String>,
    /// `used` or `not_found`.
    pub status: Status,
    /// Only for `used`: the words of the translation that matched, as they
    /// stand there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_as: Option<String>,
}

/// The result of `check_translation`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CheckedTranslation {
    /// The glossary terms of the source, in its order; at most 50.
    pub terms: Vec<CheckedTerm>,
    /// The number of different terms in the source.
    pub total: u32,
    /// How many of all terms have the status `used`.
    pub used: u32,
    /// How many of all terms have the status `not_found`.
    pub not_found: u32,
    /// What `not_found` means, and what to do before you correct a person.
    pub note: String,
}

/// One suggestion.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Suggestion {
    /// The term that matches the prefix.
    pub term: String,
    /// The language of `term`.
    pub language: Language,
    /// The Kinyarwanda headword of the entry.
    pub headword_kin: String,
    /// The id of the entry; `get_term` reads it.
    pub entry_id: String,
}

/// The result of `suggest_terms`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Suggestions {
    /// The suggestions: the exact term, then terms that start with the
    /// prefix, then terms with a later word that starts with it; shorter
    /// terms first. Empty when no term matches.
    pub suggestions: Vec<Suggestion>,
    /// The most suggestions that were asked for, after the limit of 10.
    pub limit: u32,
}
