//! The endpoint pages of `/api/v1`. The limits come from [`super::facts`];
//! the example answers come from the dictionary through the code of the
//! routes ([`super::view::json`]).
//!
//! `/api/v1` is built by ticket 03 with the kit crate `agent-surface`,
//! whose answers have the envelope `{"success": true, "data": …}` (kit
//! README). When the registry of ticket 03 exists, these pages take the
//! parameters and examples from it.

use ink_core::Index;

use super::docs::Endpoint;
use super::facts::{ANONYMOUS, DEFAULT_LIMIT, WITH_KEY};
use super::pretty::pretty;
use super::snippets::{Seg, Tab, samples, text};
use super::view::json;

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
    /// The path with its parameters, for example `/api/v1/terms/{entry_id}`.
    pub path: &'static str,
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

fn param(
    name: &'static str,
    kind: &'static str,
    default: Option<String>,
    description: &str,
) -> Param {
    Param {
        name,
        kind,
        required: false,
        default,
        description: text(description),
    }
}

fn required(name: &'static str, kind: &'static str, description: &str) -> Param {
    Param {
        required: true,
        ..param(name, kind, None, description)
    }
}

fn authorization() -> Param {
    param(
        "Authorization",
        "string",
        None,
        &format!(
            "Optional. `Bearer ink_live_…` with your free key. Without a key: {} requests per minute and at most {} results; with a key: {} and {}.",
            ANONYMOUS.per_minute, ANONYMOUS.max_results, WITH_KEY.per_minute, WITH_KEY.max_results
        ),
    )
}

fn ok(data: &str) -> Tab {
    Tab {
        label: "OK".to_owned(),
        status: "200".to_owned(),
        code: pretty(&format!("{{\"success\":true,\"data\":{data}}}")),
    }
}

fn limit_param() -> Param {
    param(
        "limit",
        "integer",
        Some(DEFAULT_LIMIT.to_string()),
        &format!(
            "Results per page: at most {} without a key, {} with a key. A larger value is reduced to your maximum.",
            ANONYMOUS.max_results, WITH_KEY.max_results
        ),
    )
}

/// The page of `which`; `origin` is the site address, for the examples.
pub fn endpoint(which: Endpoint, origin: &str, index: &Index) -> EndpointPage {
    let page = |p: &str| param("page", "integer", Some("1".to_owned()), p);
    match which {
        Endpoint::ListTerms => {
            let url = format!("{origin}/api/v1/terms?q=database&page=1&limit=2");
            EndpointPage {
                title: "List Terms",
                method: "GET",
                path: "/api/v1/terms",
                url: url.clone(),
                intro: vec![
                    text(
                        "Search and browse dictionary entries. With `q`, results are ranked by similarity to the Kinyarwanda headword, the English terms and the French terms, so a small typing error still finds the term. Without `q`, entries are in headword order.",
                    ),
                    text(
                        "Combine `q` with `domain`, or `letter` with `domain`. A `letter` counts only when `q` is empty.",
                    ),
                ],
                path_params: vec![],
                query_params: vec![
                    param(
                        "q",
                        "string",
                        None,
                        "Search query, in Kinyarwanda, English or French.",
                    ),
                    param(
                        "domain",
                        "string",
                        None,
                        "Exact domain name. `GET /api/v1/domains` lists the names.",
                    ),
                    param(
                        "letter",
                        "string",
                        None,
                        "One letter A–Z: entries whose headword starts with it.",
                    ),
                    page("Page number, from 1."),
                    limit_param(),
                ],
                headers: vec![authorization()],
                samples: samples(&url),
                responses: vec![ok(&json::search(index, "database", 2))],
            }
        }
        Endpoint::SearchTerms => {
            let url = format!("{origin}/api/v1/terms?q=server&limit=2");
            EndpointPage {
                title: "Search Terms",
                method: "GET",
                path: "/api/v1/terms?q={query}",
                url: url.clone(),
                intro: vec![
                    text(
                        "The search form of List Terms. Each result has a `score` from 0 to 1: the similarity of the headword counts twice, the English and French terms once each. Results with a similarity above 0.05 in any field are returned, best first.",
                    ),
                    text(
                        "Search ignores case. It compares groups of three characters, so word order and small typing errors matter little.",
                    ),
                ],
                path_params: vec![],
                query_params: vec![
                    required("q", "string", "The search query."),
                    param("domain", "string", None, "Optionally narrow to one domain."),
                    page("Page number, from 1."),
                    limit_param(),
                ],
                headers: vec![authorization()],
                samples: samples(&url),
                responses: vec![ok(&json::search(index, "server", 2))],
            }
        }
        Endpoint::GetTerm => {
            let id = super::view::first(index).map_or("rcha-it-000001", |e| e.entry_id);
            let url = format!("{origin}/api/v1/terms/{id}");
            EndpointPage {
                title: "Get Term Details",
                method: "GET",
                path: "/api/v1/terms/{entry_id}",
                url: url.clone(),
                intro: vec![
                    text(
                        "One dictionary entry by its `entry_id`: the Kinyarwanda headword, pronunciation, synonym, English and French terms, the Kinyarwanda definition, the page in the printed dictionary, and the domain.",
                    ),
                    text(
                        "Ids are stable: you can store them and link to `/entry/{entry_id}` on this site.",
                    ),
                ],
                path_params: vec![required(
                    "entry_id",
                    "string",
                    &format!("The entry id, for example `{id}`."),
                )],
                query_params: vec![],
                headers: vec![authorization()],
                samples: samples(&url),
                responses: json::entry(index, id)
                    .map(|body| ok(&body))
                    .into_iter()
                    .collect(),
            }
        }
        Endpoint::TranslateTerm => {
            let url = format!("{origin}/api/v1/translate?term=computer");
            EndpointPage {
                title: "Translate Term",
                method: "GET",
                path: "/api/v1/translate",
                url: url.clone(),
                intro: vec![text(
                    "The Kinyarwanda entries of an exact English or French term. Case, spaces around the term, runs of spaces and the forms of the apostrophe do not matter. Some terms belong to more than one entry: all of them are returned.",
                )],
                path_params: vec![],
                query_params: vec![required(
                    "term",
                    "string",
                    "An English or French term, for example `computer`.",
                )],
                headers: vec![authorization()],
                samples: samples(&url),
                responses: vec![ok(&json::translate(index, "computer"))],
            }
        }
        Endpoint::ListDomains => {
            let url = format!("{origin}/api/v1/domains");
            EndpointPage {
                title: "List Domains",
                method: "GET",
                path: "/api/v1/domains",
                url: url.clone(),
                intro: vec![
                    text(
                        "All subject domains of the dictionary, by name. Use a `name` as the `domain` filter of List Terms.",
                    ),
                    text(
                        "The list is small and changes only with a new edition of the data: you can keep it for a session.",
                    ),
                ],
                path_params: vec![],
                query_params: vec![],
                headers: vec![authorization()],
                samples: samples(&url),
                responses: vec![ok(&json::domain_list(index))],
            }
        }
    }
}
