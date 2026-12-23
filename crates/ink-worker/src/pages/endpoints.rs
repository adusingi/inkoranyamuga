//! The endpoint pages of `/api/v1`. The path, the parameters and their
//! descriptions come from the registry of `ink-tools`; the example
//! answers come from the registry too ([`super::answers`]), so a page
//! cannot show a field, a parameter or a path that the API does not have.

use std::rc::Rc;

use agent_surface::{ParamKind, RestInput, ToolDef};
use ink_core::Index;
use ink_tools::{Glossary, REGISTRY};

use super::answers::{self, As};
use super::docs::Endpoint;
use super::facts::{ANONYMOUS, DEFAULT_LIMIT, WITH_KEY};
use super::pretty::pretty;
use super::snippets::{Seg, Tab, samples, text};

/// One parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// The name.
    pub name: &'static str,
    /// `string`, `integer`.
    pub kind: &'static str,
    /// Whether the request needs it.
    pub required: bool,
    /// The default, if any.
    pub default: Option<String>,
    /// What it does.
    pub description: Vec<Seg>,
}

/// The data of one endpoint page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointPage {
    /// The page title.
    pub title: &'static str,
    /// `GET`.
    pub method: &'static str,
    /// The path with its parameters, for example `/api/v1/terms/{id}`.
    pub path: String,
    /// The full address of the example request.
    pub url: String,
    /// The paragraphs under the title.
    pub intro: Vec<Vec<Seg>>,
    /// Path parameters.
    pub path_params: Vec<Param>,
    /// Query parameters.
    pub query_params: Vec<Param>,
    /// Headers.
    pub headers: Vec<Param>,
    /// The request in several languages.
    pub samples: Vec<Tab>,
    /// Example answers.
    pub responses: Vec<Tab>,
}

impl EndpointPage {
    /// The parameter lists with their titles, in the order of the page.
    pub fn param_sections(&self) -> [(&'static str, &[Param]); 3] {
        [
            ("Path Parameters", &self.path_params),
            ("Query Parameters", &self.query_params),
            ("Headers", &self.headers),
        ]
    }
}

/// The tool behind `which`.
pub fn tool(which: Endpoint) -> Option<&'static ToolDef<Glossary>> {
    REGISTRY.tool(match which {
        Endpoint::ListTerms | Endpoint::SearchTerms => "search_terms",
        Endpoint::GetTerm => "get_term",
        Endpoint::TranslateTerm => "translate_term",
        Endpoint::ListDomains => "list_domains",
    })
}

/// A parameter of the registry. Path parameters are always required.
fn param(p: &agent_surface::Param, in_path: bool) -> Param {
    Param {
        name: p.name,
        kind: match p.kind {
            ParamKind::Integer => "integer",
            ParamKind::Text | ParamKind::IdOrSlug => "string",
        },
        required: in_path || p.required,
        default: match p.name {
            "page" => Some("1".to_owned()),
            "limit" => Some(DEFAULT_LIMIT.to_string()),
            _ => None,
        },
        description: text(p.description),
    }
}

/// The key headers that every endpoint reads.
fn headers() -> Vec<Param> {
    let header = |name, description: String| Param {
        name,
        kind: "string",
        required: false,
        default: None,
        description: text(&description),
    };
    vec![
        header(
            "Authorization",
            format!(
                "Optional. `Bearer ink_live_…` with your free key; the word `Bearer` in any case. Without a key: {} requests per minute and at most {} results; with a key: {} and {}. A key that is not valid is a 401, also here.",
                ANONYMOUS.per_minute, ANONYMOUS.max_results, WITH_KEY.per_minute, WITH_KEY.max_results
            ),
        ),
        header(
            "X-API-Key",
            "Optional. The key alone, instead of `Authorization`. Two different keys in the two headers are a 401.".to_owned(),
        ),
    ]
}

/// An answer tab.
fn answer(label: &str, status: u16, body: &str) -> Tab {
    Tab {
        label: label.to_owned(),
        status: status.to_string(),
        code: pretty(body),
    }
}

/// The answer tab of `GET target`, with its real status.
fn example(index: &Rc<Index>, label: &str, target: &str) -> Option<Tab> {
    let res = answers::get(index, target, As::Anonymous)?;
    Some(answer(
        label,
        res.status,
        &String::from_utf8_lossy(&res.body),
    ))
}

/// The page of `which`; `origin` is the site address, for the examples.
/// `None` when the registry has no tool for it.
pub fn endpoint(which: Endpoint, origin: &str, index: &Rc<Index>) -> Option<EndpointPage> {
    let tool = tool(which)?;
    let rest = &tool.rest;
    let query = match rest.input {
        RestInput::Query(params) => params,
        RestInput::JsonBody => &[],
    };
    let mut path = rest.path.to_owned();
    let mut query_params: Vec<Param> = query.iter().map(|p| param(p, false)).collect();
    let mut intro = vec![text(tool.description)];
    let (title, target, more) = match which {
        Endpoint::ListTerms => (
            "List Terms",
            "/api/v1/terms?q=database&page=1&limit=2".to_owned(),
            vec![],
        ),
        Endpoint::SearchTerms => {
            path.push_str("?q={query}");
            query_params.retain(|p| p.name != "letter");
            intro = vec![
                text(
                    "The search form of List Terms. Each result has a `score` from 0 to 1: the similarity of the headword counts twice, the English and French terms once each. An entry is returned when one of these fields has a similarity above 0.05, or when it has exactly `q` as a term.",
                ),
                text(
                    "The entries that have exactly `q` as their headword, synonym, English term or French term come first. The other entries follow, highest score first. So the first result can have a lower score than the second.",
                ),
                text(
                    "Search ignores case. It compares groups of three characters, so word order and small typing errors matter little. A `letter` counts only without `q`.",
                ),
            ];
            (
                "Search Terms",
                "/api/v1/terms?q=server&limit=2".to_owned(),
                vec![],
            )
        }
        Endpoint::GetTerm => {
            let id = super::view::first(index).map_or("rcha-it-000001", |e| e.entry_id);
            intro.push(text(
                "Ids are stable: you can store them and link to `/entry/{id}` on this site.",
            ));
            (
                "Get Term Details",
                format!("/api/v1/terms/{id}"),
                vec![("Not found", "/api/v1/terms/no-such-id")],
            )
        }
        Endpoint::TranslateTerm => (
            "Translate Term",
            "/api/v1/translate?term=computer".to_owned(),
            vec![("No exact match", "/api/v1/translate?term=hello%20world")],
        ),
        Endpoint::ListDomains => ("List Domains", "/api/v1/domains".to_owned(), vec![]),
    };
    let url = format!("{origin}{target}");
    let responses = std::iter::once(("OK", target.as_str()))
        .chain(more)
        .filter_map(|(label, t)| example(index, label, t))
        .collect();
    Some(EndpointPage {
        title,
        method: "GET",
        path,
        url: url.clone(),
        intro,
        path_params: rest.path_params.iter().map(|p| param(p, true)).collect(),
        query_params,
        headers: headers(),
        samples: samples(&url),
        responses,
    })
}
