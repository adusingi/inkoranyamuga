//! The four tools of the glossary. Each reads the dictionary of the request's
//! [`Glossary`] and checks what `schemars` limits only describe.

use agent_surface::{Access, Effects, Param, ParamKind, Rest, Tool, ToolError};
use ink_core::{Order, SearchOptions};

use crate::Glossary;
use crate::types::{
    Domain, DomainList, GetInput, NoInput, SearchHit, SearchInput, SearchPage, Term,
    TranslateInput, Translation,
};

/// The longest `q` or `term`, in characters. The longest term of the
/// dictionary has fewer than 120.
pub(crate) const MAX_TEXT_CHARS: usize = 200;

/// The answer of `translate_term` when no entry has the term.
const NO_MATCH: &str = "No entry has exactly this English or French term. \
Call search_terms with it to find similar terms; they are not translations.";

const fn query(name: &'static str, description: &'static str, kind: ParamKind) -> Param {
    Param {
        name,
        description,
        required: false,
        kind,
        example: "",
    }
}

const Q: Param = Param {
    example: "computer",
    ..query(
        "q",
        "Text to find, in Kinyarwanda, English or French.",
        ParamKind::Text,
    )
};
const DOMAIN: Param = Param {
    example: "Ikoranabuhanga rya mudasobwa",
    ..query(
        "domain",
        "A domain name exactly as list_domains gives it.",
        ParamKind::Text,
    )
};
const LETTER: Param = Param {
    example: "m",
    ..query(
        "letter",
        "First letter of the headword, A to Z; only without q.",
        ParamKind::Text,
    )
};
const PAGE: Param = Param {
    example: "1",
    ..query("page", "The page, from 1.", ParamKind::Integer)
};
const LIMIT: Param = Param {
    example: "20",
    ..query(
        "limit",
        "Results per page: at most 20 without an API key, 100 with one.",
        ParamKind::Integer,
    )
};
const ID: Param = Param {
    name: "id",
    description: "The entry_id of the entry.",
    required: true,
    kind: ParamKind::Text,
    example: "rcha-it-000988",
};
const TERM: Param = Param {
    name: "term",
    description: "An English or French term.",
    required: true,
    kind: ParamKind::Text,
    example: "computer",
};

/// `text`, or an error that names the field when it is longer than `max`
/// characters.
pub(crate) fn text<'a>(name: &str, text: &'a str, max: usize) -> Result<&'a str, ToolError> {
    if text.chars().count() > max {
        return Err(ToolError::invalid(format!(
            "{name} is longer than {max} characters"
        )));
    }
    Ok(text)
}

/// `search_terms`.
pub struct SearchTerms;
impl Tool<Glossary> for SearchTerms {
    const NAME: &'static str = "search_terms";
    const TITLE: &'static str = "Search the glossary";
    const DESCRIPTION: &'static str = "Search the Kinyarwanda IT glossary by similarity. q is compared with the Kinyarwanda headword and its synonyms and with the English and French terms of each entry, so it may be in any of the three languages, a part of a word, or slightly misspelled. The entries that have exactly q as a term come first (case, extra spaces and the form of the apostrophe do not count); the other results follow, most similar first. score is the similarity, from 0 to 1, so an exact entry can have a lower score than the result after it. Without q, it lists entries in Kinyarwanda alphabetical order, optionally only one letter or one domain. Results are similar terms, not translations: check english_terms and french_terms. To translate an exact English or French term, use translate_term instead. An empty result (total 0) means that no entry is similar; do not invent a Kinyarwanda term. A limit above your maximum (20 without an API key, 100 with one) is reduced, and the answer gives the limit that was used.";
    const ACCESS: Access = Access::Public;
    const REST: Rest = Rest::get("/api/v1/terms", &[], &[Q, DOMAIN, LETTER, PAGE, LIMIT]);
    const EFFECTS: Effects = Effects::READ;
    const TAGS: &'static [&'static str] = &["glossary", "kinyarwanda", "search"];
    const EXAMPLE: &'static str = r#"{"q":"computer","limit":5}"#;
    type Input = SearchInput;
    type Output = SearchPage;

    async fn call(backend: &Glossary, input: SearchInput) -> Result<SearchPage, ToolError> {
        let index = backend.index()?;
        let q = text("q", input.q.as_deref().unwrap_or(""), MAX_TEXT_CHARS)?;
        if let Some(letter) = &input.letter
            && !(letter.len() == 1 && letter.as_bytes()[0].is_ascii_alphabetic())
        {
            return Err(ToolError::invalid("letter must be one letter from A to Z"));
        }
        let limits = backend.limits;
        let limit = input.limit.unwrap_or(limits.default).clamp(1, limits.max);
        let options = SearchOptions {
            domain: input.domain.as_deref(),
            letter: input.letter.as_deref(),
            page: Some(i64::from(input.page.unwrap_or(1).max(1))),
            limit: Some(i64::from(limit)),
            order: Order::ExactFirst,
        };
        let page = index.search(q, &options);
        let results = page
            .hits
            .iter()
            .map(|hit| SearchHit {
                term: Term::of(index, &hit.entry),
                score: hit.score,
            })
            .collect();
        Ok(SearchPage {
            results,
            total: u64::try_from(page.total).unwrap_or(u64::MAX),
            page: page.page,
            limit: page.limit,
            max_limit: limits.max,
        })
    }
}

/// `get_term`.
pub struct GetTerm;
impl Tool<Glossary> for GetTerm {
    const NAME: &'static str = "get_term";
    const TITLE: &'static str = "Get one entry";
    const DESCRIPTION: &'static str = "Get one entry of the glossary by its entry_id (for example rcha-it-000988), as search_terms and translate_term give it: the Kinyarwanda term, its pronunciation, its English and French equivalents, its definition in Kinyarwanda, its domain and its page in the source book. An unknown id is a not_found error.";
    const ACCESS: Access = Access::Public;
    const REST: Rest = Rest::get("/api/v1/terms/{id}", &[ID], &[]);
    const EFFECTS: Effects = Effects::READ;
    const TAGS: &'static [&'static str] = &["glossary", "kinyarwanda"];
    const EXAMPLE: &'static str = r#"{"id":"rcha-it-000988"}"#;
    type Input = GetInput;
    type Output = Term;

    async fn call(backend: &Glossary, input: GetInput) -> Result<Term, ToolError> {
        let index = backend.index()?;
        index
            .entries()
            .find(|e| e.entry_id == input.id)
            .map(|e| Term::of(index, &e))
            .ok_or_else(|| ToolError::not_found("No entry has this id"))
    }
}

/// `list_domains`.
pub struct ListDomains;
impl Tool<Glossary> for ListDomains {
    const NAME: &'static str = "list_domains";
    const TITLE: &'static str = "List the domains";
    const DESCRIPTION: &'static str = "List the domains (subject areas) of the glossary. The names are in Kinyarwanda, for example \"Ikoranabuhanga rya mudasobwa\" (computer technology) or \"Ikoranabuhanga rya murandasi\" (internet technology). Give a name exactly as listed to the domain filter of search_terms.";
    const ACCESS: Access = Access::Public;
    const REST: Rest = Rest::get("/api/v1/domains", &[], &[]);
    const EFFECTS: Effects = Effects::READ;
    const TAGS: &'static [&'static str] = &["glossary", "kinyarwanda"];
    const EXAMPLE: &'static str = "{}";
    type Input = NoInput;
    type Output = DomainList;

    async fn call(backend: &Glossary, _input: NoInput) -> Result<DomainList, ToolError> {
        let mut domains: Vec<Domain> = backend
            .index()?
            .domains()
            .iter()
            .map(|d| Domain {
                id: d.id,
                name: d.name.clone(),
            })
            .collect();
        domains.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(DomainList { domains })
    }
}

/// `translate_term`.
pub struct TranslateTerm;
impl Tool<Glossary> for TranslateTerm {
    const NAME: &'static str = "translate_term";
    const TITLE: &'static str = "Translate a term into Kinyarwanda";
    const DESCRIPTION: &'static str = "Translate an English or French IT term into Kinyarwanda. It returns every entry that has exactly this term among its English or French terms; case, extra spaces and the form of the apostrophe do not count. One term can belong to several entries: read the definition (in Kinyarwanda) and the domain of each. When no entry has exactly this term, matches is empty and note says so; then call search_terms for similar terms, and do not present them as translations. For a Kinyarwanda word, use search_terms.";
    const ACCESS: Access = Access::Public;
    const REST: Rest = Rest::get("/api/v1/translate", &[], &[TERM]);
    const EFFECTS: Effects = Effects::READ;
    const TAGS: &'static [&'static str] = &["glossary", "kinyarwanda", "translation"];
    const EXAMPLE: &'static str = r#"{"term":"computer"}"#;
    type Input = TranslateInput;
    type Output = Translation;

    async fn call(backend: &Glossary, input: TranslateInput) -> Result<Translation, ToolError> {
        let index = backend.index()?;
        let term = text("term", &input.term, MAX_TEXT_CHARS)?;
        if term.trim().is_empty() {
            return Err(ToolError::invalid("term is empty"));
        }
        let matches: Vec<Term> = index
            .translate(term)
            .iter()
            .map(|e| Term::of(index, e))
            .collect();
        let note = matches.is_empty().then(|| NO_MATCH.to_owned());
        Ok(Translation {
            term: input.term,
            matches,
            note,
        })
    }
}
