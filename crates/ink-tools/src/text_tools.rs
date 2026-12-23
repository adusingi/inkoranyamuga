//! The three tools for agents that work on a text: `find_terms`,
//! `check_translation` and `suggest_terms` (ticket 14). The search is in
//! `ink-core`; these tools check the limits and shape the answer.

use agent_surface::{Access, Effects, Method, Param, ParamKind, Rest, Tool, ToolError};

use crate::Glossary;
use crate::text_types::{
    CheckInput, CheckedTerm, CheckedTranslation, FindInput, FoundTerm, FoundTerms, Status,
    SuggestInput, Suggestion, Suggestions,
};
use crate::tools::{MAX_TEXT_CHARS, text};

/// The longest `text`, `source` or `translation`, in characters.
pub const MAX_LONG_TEXT: usize = 2000;
/// The most terms in one answer of `find_terms` or `check_translation`.
pub const MAX_TERMS: usize = 50;
/// The most suggestions of `suggest_terms`; also its default.
pub const MAX_SUGGESTIONS: u32 = 10;
/// The shortest `prefix`, in characters.
pub const MIN_PREFIX: usize = 2;

const NONE_FOUND: &str = "The glossary has none of the words of this text as a term. \
Do not invent a Kinyarwanda term; search_terms finds similar terms, which are not translations.";

const CUT: &str =
    "The text has more than 50 terms; terms has the first 50. Send a shorter text for the others.";

const NOT_FOUND_MEANS: &str = "not_found does not mean that the translation is wrong. \
Kinyarwanda words change their form (a plural, a joined vowel), and an English or French word \
can have another sense in the sentence. Before you correct a person, read the definition_kin \
of the entries. This tool never guesses a form of a word.";

/// A long text field: not empty, at most [`MAX_LONG_TEXT`] characters.
fn long_text<'a>(name: &str, value: &'a str) -> Result<&'a str, ToolError> {
    let value = text(name, value, MAX_LONG_TEXT)?;
    if value.trim().is_empty() {
        return Err(ToolError::invalid(format!("{name} is empty")));
    }
    Ok(value)
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// `find_terms`.
pub struct FindTerms;
impl Tool<Glossary> for FindTerms {
    const NAME: &'static str = "find_terms";
    const TITLE: &'static str = "Find the glossary terms in a text";
    const DESCRIPTION: &'static str = "Find every English or French term of the Kinyarwanda IT glossary in a text (at most 2,000 characters), in the order of the text. Whole words only, and the longest term wins (\"default password\", not \"password\"). Case, extra spaces and the form of the apostrophe do not count, and a simple plural of the last word also matches (then plural is true). The same term twice is one result with a count. Each result gives the words as they stand in the text, the term, its languages and its entries, as get_term gives them: the Kinyarwanda headword, its definition in Kinyarwanda and its page in the source book. At most 50 terms; total gives the number. A word that is not found is not a term of the glossary: do not invent a Kinyarwanda term for it. To check a Kinyarwanda translation, use check_translation.";
    const ACCESS: Access = Access::Public;
    const REST: Rest = Rest::body(Method::Post, "/api/v1/find-terms", &[]);
    const EFFECTS: Effects = Effects::READ;
    const TAGS: &'static [&'static str] = &["glossary", "kinyarwanda", "translation"];
    const EXAMPLE: &'static str = r#"{"text":"Enter your password to open the file."}"#;
    type Input = FindInput;
    type Output = FoundTerms;

    async fn call(backend: &Glossary, input: FindInput) -> Result<FoundTerms, ToolError> {
        let index = backend.index()?;
        let found = index.find_terms(long_text("text", &input.text)?);
        let note = match found.len() {
            0 => Some(NONE_FOUND.to_owned()),
            n if n > MAX_TERMS => Some(CUT.to_owned()),
            _ => None,
        };
        Ok(FoundTerms {
            total: count(found.len()),
            terms: found
                .iter()
                .take(MAX_TERMS)
                .map(|f| FoundTerm::of(index, f))
                .collect(),
            note,
        })
    }
}

/// `check_translation`.
pub struct CheckTranslation;
impl Tool<Glossary> for CheckTranslation {
    const NAME: &'static str = "check_translation";
    const TITLE: &'static str = "Check the terms of a Kinyarwanda translation";
    const DESCRIPTION: &'static str = "Check a Kinyarwanda translation against the glossary. source is an English or French text and translation its Kinyarwanda translation, each at most 2,000 characters. For each glossary term of source (found as find_terms finds it), headwords lists the Kinyarwanda headword and synonyms of its entries, and status is used when translation has one of them as whole words (case and the form of the apostrophe do not count), else not_found. not_found does not mean that the translation is wrong: Kinyarwanda words change their form (a plural, a joined vowel), and an English word can have another sense in the sentence. Read the definition_kin of the entries before you correct a person. The tool never guesses a form of a word. At most 50 terms; used and not_found count all of them.";
    const ACCESS: Access = Access::Public;
    const REST: Rest = Rest::body(Method::Post, "/api/v1/check-translation", &[]);
    const EFFECTS: Effects = Effects::READ;
    const TAGS: &'static [&'static str] = &["glossary", "kinyarwanda", "translation"];
    const EXAMPLE: &'static str = r#"{"source":"Enter your password to open the file.","translation":"Andika ijambo banga kugira ngo ufungure dosiye."}"#;
    type Input = CheckInput;
    type Output = CheckedTranslation;

    async fn call(backend: &Glossary, input: CheckInput) -> Result<CheckedTranslation, ToolError> {
        let index = backend.index()?;
        let source = long_text("source", &input.source)?;
        let translation = long_text("translation", &input.translation)?;
        let checked = index.check_translation(source, translation);
        let used = checked.iter().filter(|c| c.used.is_some()).count();
        let mut note = NOT_FOUND_MEANS.to_owned();
        if checked.is_empty() {
            note = format!("{NONE_FOUND} {note}");
        } else if checked.len() > MAX_TERMS {
            note = format!("{CUT} {note}");
        }
        let terms = checked
            .iter()
            .take(MAX_TERMS)
            .map(|c| CheckedTerm {
                term: FoundTerm::of(index, &c.found),
                headwords: c.headwords.iter().map(|s| (*s).to_owned()).collect(),
                status: if c.used.is_some() {
                    Status::Used
                } else {
                    Status::NotFound
                },
                used_as: c.used.map(str::to_owned),
            })
            .collect();
        Ok(CheckedTranslation {
            terms,
            total: count(checked.len()),
            used: count(used),
            not_found: count(checked.len() - used),
            note,
        })
    }
}

const PREFIX: Param = Param {
    name: "prefix",
    description: "The beginning of a word in Kinyarwanda, English or French; at least 2 characters.",
    required: true,
    kind: ParamKind::Text,
    example: "pass",
};
const LIMIT: Param = Param {
    name: "limit",
    description: "The most suggestions, 1 to 10 (default 10).",
    required: false,
    kind: ParamKind::Integer,
    example: "5",
};

/// `suggest_terms`.
pub struct SuggestTerms;
impl Tool<Glossary> for SuggestTerms {
    const NAME: &'static str = "suggest_terms";
    const TITLE: &'static str = "Suggest terms while a person types";
    const DESCRIPTION: &'static str = "Suggest glossary terms for the beginning of a word that a person types, in Kinyarwanda, English or French (prefix, at least 2 characters). At most limit suggestions (default and most 10): first the term that is equal to prefix, then the terms that start with it, then the terms with a later word that starts with it; shorter terms first. Each suggestion gives the term, its language, the Kinyarwanda headword and the entry_id; get_term reads the entry. An empty list means that no term matches. A writing tool calls it when the person stops typing for 250 ms, and with an API key.";
    const ACCESS: Access = Access::Public;
    const REST: Rest = Rest::get("/api/v1/suggest", &[], &[PREFIX, LIMIT]);
    const EFFECTS: Effects = Effects::READ;
    const TAGS: &'static [&'static str] = &["glossary", "kinyarwanda", "search"];
    const EXAMPLE: &'static str = r#"{"prefix":"pass","limit":5}"#;
    type Input = SuggestInput;
    type Output = Suggestions;

    async fn call(backend: &Glossary, input: SuggestInput) -> Result<Suggestions, ToolError> {
        let index = backend.index()?;
        let prefix = text("prefix", &input.prefix, MAX_TEXT_CHARS)?;
        if prefix.trim().chars().count() < MIN_PREFIX {
            return Err(ToolError::invalid(format!(
                "prefix must have at least {MIN_PREFIX} characters"
            )));
        }
        let limit = input
            .limit
            .unwrap_or(MAX_SUGGESTIONS)
            .clamp(1, MAX_SUGGESTIONS);
        let suggestions = index
            .suggest(prefix, limit as usize)
            .into_iter()
            .map(|s| Suggestion {
                term: s.term.to_owned(),
                language: s.language.into(),
                headword_kin: s.entry.headword_kin.to_owned(),
                entry_id: s.entry.entry_id.to_owned(),
            })
            .collect();
        Ok(Suggestions { suggestions, limit })
    }
}
