//! The agent tools of Inkoranyamuga, defined once on the kit crate
//! `agent-surface`: `search_terms`, `get_term`, `list_domains` and
//! `translate_term` (map decision D7), and `find_terms`,
//! `check_translation` and `suggest_terms` (ticket 14). REST under `/api/v1`, OpenAPI, MCP,
//! UTCP, the A2A card and `llms.txt` are all generated from [`REGISTRY`].
//!
//! No Workers runtime and no I/O: the host (`ink-worker`) decides about
//! the caller, loads the dictionary and gives both to a [`Glossary`] for
//! each request.
//!
//! Modules: `service` holds the texts for agents, `types` and
//! `text_types` the inputs and outputs, `tools` the four tools of the
//! glossary, `text_tools` the three tools that work on a text.

mod service;
mod text_tools;
mod text_types;
mod tools;
mod types;

use std::rc::Rc;

use agent_surface::{Registry, ToolDef, ToolError};
use ink_core::Index;

pub use service::SERVICE;
pub use text_tools::{MAX_LONG_TEXT, MAX_SUGGESTIONS, MAX_TERMS, MIN_PREFIX};
pub use text_types::{
    CheckInput, CheckedTerm, CheckedTranslation, FindInput, FoundTerm, FoundTerms, Language,
    Status, SuggestInput, Suggestion, Suggestions,
};
pub use types::{
    Domain, DomainList, GetInput, NoInput, SearchHit, SearchInput, SearchPage, Term,
    TranslateInput, Translation,
};

/// The result limits of one caller (map decision D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The page size when the caller asks for none.
    pub default: u32,
    /// The largest page size; a larger `limit` is reduced to it.
    pub max: u32,
}

impl Limits {
    /// A caller without an API key: at most 20 results.
    pub const ANONYMOUS: Self = Self {
        default: ink_core::DEFAULT_LIMIT,
        max: 20,
    };
    /// A caller with an active API key: at most 100 results, the largest
    /// page of the search.
    pub const KEY: Self = Self {
        default: ink_core::DEFAULT_LIMIT,
        max: ink_core::MAX_LIMIT,
    };
}

/// The backend of one request: the dictionary (when it loaded) and the
/// limits of the caller.
pub struct Glossary {
    index: Option<Rc<Index>>,
    limits: Limits,
}

impl Glossary {
    /// A backend over `index`. `None`: the dictionary did not load, and
    /// every tool answers 500 `internal_error`.
    #[must_use]
    pub fn new(index: Option<Rc<Index>>, limits: Limits) -> Self {
        Self { index, limits }
    }

    /// The dictionary, or the error of a dictionary that did not load.
    fn index(&self) -> Result<&Index, ToolError> {
        self.index.as_deref().ok_or_else(ToolError::internal)
    }
}

/// The seven tools, in the order that every interface lists them.
pub static TOOLS: [ToolDef<Glossary>; 7] = [
    ToolDef::of::<tools::SearchTerms>(),
    ToolDef::of::<tools::GetTerm>(),
    ToolDef::of::<tools::ListDomains>(),
    ToolDef::of::<tools::TranslateTerm>(),
    ToolDef::of::<text_tools::FindTerms>(),
    ToolDef::of::<text_tools::CheckTranslation>(),
    ToolDef::of::<text_tools::SuggestTerms>(),
];

/// The registry of the agent surface.
pub static REGISTRY: Registry<Glossary> = Registry::new(SERVICE, &TOOLS);
