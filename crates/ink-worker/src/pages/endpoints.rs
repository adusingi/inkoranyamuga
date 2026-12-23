//! The endpoint pages of `/api/v1`. The path, the parameters and their
//! descriptions come from the registry of `ink-tools`; the example
//! answers come from the registry too ([`super::answers`]), so a page
//! cannot show a field, a parameter or a path that the API does not have.

use std::rc::Rc;

use agent_surface::{ParamKind, RestInput, ToolDef};
use ink_core::Index;
use ink_tools::{Glossary, MAX_SUGGESTIONS, REGISTRY};
use serde_json::json;

use super::answers::{self, As};
use super::docs::Endpoint;
use super::facts::{ANONYMOUS, DEFAULT_LIMIT, WITH_KEY};
use super::guide::{Guide, entry};
use super::pretty::pretty;
use super::snippets::{Seg, Tab, post_samples, samples, text};

/// One parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// The name.
    pub name: String,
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
    /// `GET` or `POST`.
    pub method: &'static str,
    /// The path with its parameters, for example `/api/v1/terms/{id}`.
    pub path: String,
    /// The full address of the example request.
    pub url: String,
    /// The paragraphs under the title.
    pub intro: Vec<Vec<Seg>>,
    /// The page of the guide that uses this endpoint step by step.
    pub guide: Option<&'static super::guide::Entry>,
    /// Path parameters.
    pub path_params: Vec<Param>,
    /// Query parameters.
    pub query_params: Vec<Param>,
    /// The fields of the JSON body.
    pub body_params: Vec<Param>,
    /// Headers.
    pub headers: Vec<Param>,
    /// The request in several languages.
    pub samples: Vec<Tab>,
    /// Example answers.
    pub responses: Vec<Tab>,
}

impl EndpointPage {
    /// The parameter lists with their titles, in the order of the page.
    pub fn param_sections(&self) -> [(&'static str, &[Param]); 4] {
        [
            ("Path Parameters", &self.path_params),
            ("Query Parameters", &self.query_params),
            ("Body", &self.body_params),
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
        Endpoint::FindTerms => "find_terms",
        Endpoint::CheckTranslation => "check_translation",
        Endpoint::SuggestTerms => "suggest_terms",
    })
}

/// A parameter of the registry. Path parameters are always required.
fn param(p: &agent_surface::Param, in_path: bool, tool: &str) -> Param {
    Param {
        name: p.name.to_owned(),
        kind: match p.kind {
            ParamKind::Integer => "integer",
            ParamKind::Text | ParamKind::IdOrSlug => "string",
        },
        required: in_path || p.required,
        default: match p.name {
            "page" => Some("1".to_owned()),
            "limit" if tool == "suggest_terms" => Some(MAX_SUGGESTIONS.to_string()),
            "limit" => Some(DEFAULT_LIMIT.to_string()),
            _ => None,
        },
        description: text(p.description),
    }
}

/// The fields of the JSON body of a `POST` tool, from its input schema.
fn body_params(tool: &ToolDef<Glossary>) -> Vec<Param> {
    let schema = tool.input_schema();
    let required: Vec<&str> = schema
        .get("required")
        .and_then(|r| r.as_array())
        .map(|r| r.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    let Some(fields) = schema.get("properties").and_then(|p| p.as_object()) else {
        return Vec::new();
    };
    fields
        .iter()
        .map(|(name, field)| Param {
            name: name.clone(),
            kind: "string",
            required: required.contains(&name.as_str()),
            default: None,
            description: text(
                field
                    .get("description")
                    .and_then(|d| d.as_str())
                    .unwrap_or(""),
            ),
        })
        .collect()
}

/// The key headers that every endpoint reads.
fn headers() -> Vec<Param> {
    let header = |name: &str, description: String| Param {
        name: name.to_owned(),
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

/// One example request: its label, target and JSON body (empty for `GET`).
type Example = (&'static str, String, String);

/// The answer tab of `method target` with `body`, with its real status.
fn example(index: &Rc<Index>, method: &str, (label, target, body): &Example) -> Option<Tab> {
    let res = answers::send(index, method, target, body, As::Anonymous)?;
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
    let mut query_params: Vec<Param> = query.iter().map(|p| param(p, false, tool.name)).collect();
    let method = rest.method.as_str();
    let post = |label, body: serde_json::Value| (label, rest.path.to_owned(), body.to_string());
    let get = |label, target: &str| (label, target.to_owned(), String::new());
    let mut intro = vec![text(tool.description)];
    let (title, first, more) = match which {
        Endpoint::ListTerms => (
            "List Terms",
            get("OK", "/api/v1/terms?q=database&page=1&limit=2"),
            vec![],
        ),
        Endpoint::SearchTerms => {
            path.push_str("?q={query}");
            query_params.retain(|p| p.name != "letter");
            intro = vec![
                text(
                    "The search form of List Terms. Each result has a `score` from 0 to 1: the similarity of the headword counts twice (or of a synonym, when it is higher), the English and French terms once each. An entry is returned when one of these fields has a similarity above 0.05, or when it has exactly `q` as a term.",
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
                get("OK", "/api/v1/terms?q=server&limit=2"),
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
                get("OK", &format!("/api/v1/terms/{id}")),
                vec![get("Not found", "/api/v1/terms/no-such-id")],
            )
        }
        Endpoint::TranslateTerm => (
            "Translate Term",
            get("OK", "/api/v1/translate?term=computer"),
            vec![get(
                "No exact match",
                "/api/v1/translate?term=hello%20world",
            )],
        ),
        Endpoint::ListDomains => ("List Domains", get("OK", "/api/v1/domains"), vec![]),
        Endpoint::FindTerms => (
            "Find Terms",
            post("OK", tool.example_input()),
            vec![post("No term", json!({ "text": "Hello, how are you?" }))],
        ),
        Endpoint::CheckTranslation => (
            "Check Translation",
            post("OK", tool.example_input()),
            vec![post(
                "A synonym",
                json!({ "source": "Click the print button.", "translation": "Kanda kuri incapisho." }),
            )],
        ),
        Endpoint::SuggestTerms => (
            "Suggest Terms",
            get("OK", "/api/v1/suggest?prefix=pass&limit=5"),
            vec![get("Too short", "/api/v1/suggest?prefix=p")],
        ),
    };
    let url = format!("{origin}{}", first.1);
    let samples = if first.2.is_empty() {
        samples(&url)
    } else {
        post_samples(&url, &first.2)
    };
    let responses = std::iter::once(&first)
        .chain(&more)
        .filter_map(|e| example(index, method, e))
        .collect();
    let body_params = match rest.input {
        RestInput::JsonBody => body_params(tool),
        RestInput::Query(_) => Vec::new(),
    };
    Some(EndpointPage {
        title,
        method,
        path,
        url,
        intro,
        guide: match which {
            Endpoint::FindTerms | Endpoint::CheckTranslation => Some(entry(Guide::Check)),
            Endpoint::SuggestTerms => Some(entry(Guide::Suggest)),
            _ => None,
        },
        path_params: rest
            .path_params
            .iter()
            .map(|p| param(p, true, tool.name))
            .collect(),
        query_params,
        body_params,
        headers: headers(),
        samples,
        responses,
    })
}
