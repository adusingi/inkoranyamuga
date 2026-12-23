//! The web pages name only paths and parameters that the registry of
//! `ink-tools` has: every `/api/v1` address in a page, its query
//! parameters, and the parameter and body field names of the endpoint
//! pages.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use std::rc::Rc;

use agent_surface::RestInput;
use ink_core::{Dictionary, Index};
use ink_tools::REGISTRY;
use ink_worker::pages::{self, PageRequest};

const ORIGIN: &str = "https://ink.test";

/// The headers that the endpoint pages list besides the parameters.
const HEADERS: [&str; 2] = ["Authorization", "X-API-Key"];

fn index() -> Rc<Index> {
    let json = include_str!("../../../data/dictionary.json");
    Rc::new(Index::new(Dictionary::from_json(json).unwrap()))
}

fn page(index: &Rc<Index>, path: &str) -> String {
    if path == "/get-api-key" {
        // The account handler draws it; signed out, it is the sign-in form.
        return pages::account::sign_in_form(ORIGIN, 200, None, "", "/get-api-key").body;
    }
    let page = pages::route("GET", path, "").unwrap_or_else(|| panic!("{path} is not a page"));
    let req = PageRequest {
        method: "GET",
        path,
        query: "",
        origin: ORIGIN,
    };
    pages::render(&page, &req, Some(index)).body
}

/// Whether `path` matches the template `rest` (`{name}` takes a segment).
fn matches(rest: &str, path: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (rest.split('/').collect(), path.split('/').collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(want, got)| {
            want == got || (want.starts_with('{') && !got.starts_with('{') && !got.is_empty())
        })
}

/// The problems of the `/api/v1` addresses and parameter names in `html`.
fn problems(html: &str) -> Vec<String> {
    let text = html
        .replace("&amp;", "&")
        .replace("&#38;", "&")
        .replace("&quot;", "\"")
        .replace("&#34;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'");
    let p = &REGISTRY.service.paths;
    let mut out = Vec::new();
    for (at, _) in text.match_indices(p.api) {
        let rest = &text[at..];
        let end = rest
            .find(|c: char| c.is_whitespace() || "\"'<`),\\…".contains(c))
            .unwrap_or(rest.len());
        let address = rest[..end].trim_end_matches(['.', ':']);
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        if path == p.api || path == p.openapi {
            continue;
        }
        let Some(tool) = REGISTRY.tools.iter().find(|t| matches(t.rest.path, path)) else {
            out.push(format!("no tool has the path {address}"));
            continue;
        };
        let names: Vec<&str> = match tool.rest.input {
            RestInput::Query(params) => params.iter().map(|q| q.name).collect(),
            RestInput::JsonBody => Vec::new(),
        };
        for pair in query.split('&').filter(|s| !s.is_empty()) {
            let name = pair.split('=').next().unwrap_or(pair);
            if !names.contains(&name) {
                out.push(format!("{} has no parameter {name} ({address})", tool.name));
            }
        }
    }
    let mut known: Vec<String> = REGISTRY
        .tools
        .iter()
        .flat_map(|t| {
            let query = match t.rest.input {
                RestInput::Query(params) => params,
                RestInput::JsonBody => &[],
            };
            t.rest
                .path_params
                .iter()
                .chain(query)
                .map(|q| q.name.to_owned())
        })
        .chain(HEADERS.map(str::to_owned))
        .collect();
    for tool in REGISTRY.tools {
        if matches!(tool.rest.input, RestInput::JsonBody) {
            let schema = tool.input_schema();
            let fields = schema.get("properties").and_then(|p| p.as_object());
            known.extend(fields.into_iter().flat_map(|f| f.keys().cloned()));
        }
    }
    for part in text.split("<code class=\"param-name\">").skip(1) {
        let name = part.split('<').next().unwrap_or("");
        if !known.iter().any(|k| k == name) {
            out.push(format!("the registry has no parameter {name}"));
        }
    }
    out
}

#[test]
fn the_checker_finds_a_wrong_path_and_a_wrong_parameter() {
    let html = r#"<code>/api/v1/terms/{entry_id}</code> <a href="/api/v1/terms?query=x&amp;limit=2">
        <code class="param-name">entry_id</code> /api/v1/words"#;
    assert_eq!(
        problems(html),
        [
            "no tool has the path /api/v1/terms/{entry_id}",
            "search_terms has no parameter query (/api/v1/terms?query=x&limit=2)",
            "no tool has the path /api/v1/words",
            "the registry has no parameter entry_id",
        ]
    );
    assert!(problems("<code>/api/v1/terms/{id}</code> /api/v1/terms/rcha-it-000001").is_empty());
}

#[test]
fn every_api_page_names_only_paths_and_parameters_of_the_registry() {
    let index = index();
    let sitemap = page(&index, "/sitemap.xml");
    let mut paths: Vec<String> = sitemap
        .split("<loc>")
        .skip(1)
        .filter_map(|loc| loc.split("</loc>").next())
        .filter_map(|url| url.strip_prefix(ORIGIN))
        .filter(|path| path.starts_with("/api-docs") || path.starts_with("/guide"))
        .map(str::to_owned)
        .collect();
    assert_eq!(paths.len(), 22, "{paths:?}");
    paths.extend(["/", "/about", "/get-api-key"].map(str::to_owned));
    let found: Vec<String> = paths
        .iter()
        .flat_map(|path| {
            problems(&page(&index, path))
                .into_iter()
                .map(move |p| format!("{path}: {p}"))
        })
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_endpoint_pages_list_the_parameters_of_their_tool() {
    let index = index();
    let get_term = page(&index, "/api-docs/reference/get-term");
    assert!(get_term.contains("<code class=\"param-name\">id</code>"));
    let translate = page(&index, "/api-docs/reference/translate-term");
    assert!(translate.contains("<code class=\"param-name\">term</code>"));
    let find = page(&index, "/api-docs/reference/find-terms");
    assert!(find.contains("<code class=\"param-name\">text</code>"));
    let check = page(&index, "/api-docs/reference/check-translation");
    for name in ["source", "translation"] {
        assert!(check.contains(&format!("<code class=\"param-name\">{name}</code>")));
    }
    let suggest = page(&index, "/api-docs/reference/suggest-terms");
    assert!(suggest.contains("<code class=\"param-name\">prefix</code>"));
    let list = page(&index, "/api-docs/reference/list-terms");
    for name in ["q", "domain", "letter", "page", "limit"] {
        assert!(
            list.contains(&format!("<code class=\"param-name\">{name}</code>")),
            "{name}"
        );
    }
}

#[test]
fn the_page_for_agents_has_the_a2a_address_a_request_and_its_real_answer() {
    let html = page(&index(), "/api-docs/reference/agents");
    let text = html
        .replace("&#34;", "\"")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    for part in [
        "<h1 class=\"doc-title\">MCP, A2A and UTCP</h1>",
        "A2A (Agent2Agent) is an open protocol",
        "https://ink.test/a2a</a>",
        "curl https://ink.test/a2a \\",
        "-H 'A2A-Version: 1.0'",
        "\"method\":\"SendMessage\"",
        "\"skill\":\"translate_term\"",
        "\"state\": \"TASK_STATE_COMPLETED\"",
        "\"headword_kin\": \"Mudasobwa\"",
    ] {
        assert!(text.contains(part), "{part}");
    }
    let menu = page(&index(), "/api-docs");
    assert!(menu.contains(">MCP, A2A and UTCP<"), "the menu names A2A");
}
