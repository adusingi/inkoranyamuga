//! The code boxes and tables of the API pages that are not endpoints.
//! Paths, tool names and titles come from the registry of `ink-tools`;
//! the answers of `/api/v1` come from the registry too
//! ([`super::answers`]). The legacy parts are in [`super::legacy_prose`].

use std::rc::Rc;

use agent_surface::MAX_BODY_BYTES;
use ink_core::Index;
use ink_tools::REGISTRY;

use super::answers::{self, As};
use super::docs::Endpoint;
use super::endpoints::tool;
use super::facts::{LEGACY_PER_MINUTE, RETRY_AFTER_SECS};
use super::legacy_prose::{http, legacy_429};
use super::snippets::{Tab, tab};
use super::view::json;

const KEY: &str = "ink_live_YOUR_API_KEY";

/// The requests of the quick start, without a key.
pub fn quick(origin: &str) -> Vec<Tab> {
    let url = format!("{origin}/api/v1/terms?q=database&limit=5");
    vec![
        tab("curl", format!("curl \"{url}\"")),
        tab(
            "Node.js",
            format!(
                "const res = await fetch(\"{url}\");\nconst data = await res.json();\nconsole.log(data);"
            ),
        ),
        tab(
            "Python",
            format!(
                "import requests\n\nres = requests.get(\n    \"{origin}/api/v1/terms\",\n    params={{\"q\": \"database\", \"limit\": 5}},\n)\nprint(res.json())"
            ),
        ),
        tab(
            "PHP",
            format!("<?php\n$response = file_get_contents(\"{url}\");\necho $response;"),
        ),
        tab(
            "Ruby",
            format!("require \"net/http\"\nrequire \"uri\"\n\nputs Net::HTTP.get(URI(\"{url}\"))"),
        ),
    ]
}

/// The endpoint table of the introduction: method, path, title, page.
pub fn summary() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    let pages = [
        (Endpoint::ListTerms, "/api-docs/reference/list-terms"),
        (Endpoint::GetTerm, "/api-docs/reference/get-term"),
        (
            Endpoint::TranslateTerm,
            "/api-docs/reference/translate-term",
        ),
        (Endpoint::ListDomains, "/api-docs/reference/list-domains"),
        (Endpoint::FindTerms, "/api-docs/reference/find-terms"),
        (
            Endpoint::CheckTranslation,
            "/api-docs/reference/check-translation",
        ),
        (Endpoint::SuggestTerms, "/api-docs/reference/suggest-terms"),
    ];
    let mut rows: Vec<_> = pages
        .into_iter()
        .filter_map(|(which, href)| {
            tool(which).map(|t| (t.rest.method.as_str(), t.rest.path, t.title, href))
        })
        .collect();
    rows.push((
        "POST",
        REGISTRY.service.paths.mcp,
        "MCP server for agents",
        "/api-docs/reference/agents",
    ));
    rows
}

/// The key sent as Bearer token.
pub fn bearer(origin: &str) -> Vec<Tab> {
    vec![
        tab(
            "curl",
            format!("curl {origin}/api/v1/domains \\\n  -H \"Authorization: Bearer {KEY}\""),
        ),
        tab(
            "Node.js",
            format!(
                "await fetch(\"{origin}/api/v1/domains\", {{\n  headers: {{ Authorization: \"Bearer {KEY}\" }},\n}});"
            ),
        ),
        tab(
            "Python",
            format!(
                "requests.get(\n    \"{origin}/api/v1/domains\",\n    headers={{\"Authorization\": \"Bearer {KEY}\"}},\n)"
            ),
        ),
    ]
}

/// The key sent as `X-API-Key`.
pub fn x_api_key(origin: &str) -> Vec<Tab> {
    vec![tab(
        "curl",
        format!("curl {origin}/api/v1/domains \\\n  -H \"X-API-Key: {KEY}\""),
    )]
}

/// A check of a key on a legacy route, with the real start of the answer.
pub fn verify(origin: &str, index: &Index) -> Vec<Tab> {
    let body = json::domains(index);
    let start: String = body.chars().take(48).collect();
    vec![tab(
        "curl",
        format!(
            "curl -i {origin}/api/domains \\\n  -H \"Authorization: Bearer {KEY}\"\n\n# HTTP/1.1 200 OK\n# content-type: application/json\n#\n# {start}…"
        ),
    )]
}

/// The answer of `/api/v1/domains` for `who`, as an HTTP text.
fn v1(index: &Rc<Index>, target: &str, who: As, reason: &str) -> Option<String> {
    answers::get(index, target, who).map(|res| answers::http_text(&res, reason))
}

/// A 429 answer of `/api/v1`, of a legacy route, and a retry loop.
pub fn too_many(index: &Rc<Index>) -> Vec<Tab> {
    let mut out: Vec<Tab> = v1(
        index,
        "/api/v1/domains",
        As::RateLimited(RETRY_AFTER_SECS),
        "Too Many Requests",
    )
    .map(|text| tab("/api/v1 answer", text))
    .into_iter()
    .collect();
    out.push(tab(
        "Legacy answer",
        http("429 Too Many Requests", &legacy_429()),
    ));
    out.push(tab(
        "Node.js retry",
        "async function fetchWithRetry(url, opts, max = 3) {\n  for (let i = 0; i <= max; i++) {\n    const res = await fetch(url, opts);\n    if (res.status !== 429) return res;\n    const wait = Number(res.headers.get(\"retry-after\") ?? 60);\n    await new Promise(r => setTimeout(r, wait * 1000));\n  }\n  throw new Error(\"Exceeded retry budget\");\n}",
    ));
    out
}

/// The error answers of `/api/v1`, made by the registry.
pub fn v1_errors(index: &Rc<Index>) -> Vec<Tab> {
    [
        (
            "400",
            "/api/v1/terms?limit=ten",
            As::Anonymous,
            "Bad Request",
        ),
        ("401", "/api/v1/domains", As::BadKey, "Unauthorized"),
        (
            "404",
            "/api/v1/terms/no-such-id",
            As::Anonymous,
            "Not Found",
        ),
        (
            "429",
            "/api/v1/domains",
            As::RateLimited(RETRY_AFTER_SECS),
            "Too Many Requests",
        ),
    ]
    .into_iter()
    .filter_map(|(label, target, who, reason)| {
        v1(index, target, who, reason).map(|text| tab(label, text))
    })
    .collect()
}

/// Which statuses a page lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Every status of `/api/v1`, MCP and UTCP.
    All,
    /// One REST endpoint: whether it has query and path parameters.
    Rest {
        /// Query parameters: a value can be a 400.
        query: bool,
        /// A JSON body: a field can be a 400, a large body a 413.
        body: bool,
        /// Path parameters: an unknown id is a 404.
        path: bool,
    },
}

/// The status table: status, error code, meaning.
pub fn statuses(scope: Scope) -> Vec<(&'static str, &'static str, String)> {
    let all = [
        ("200", "", "Success: {\"success\": true, \"data\": …}.".to_owned()),
        ("400", "invalid_request", "A parameter or a body field that is not valid: missing, empty, not a whole number, or too long. The message names the field and its limit.".to_owned()),
        ("401", "unauthorized", "A key that is not valid: malformed, unknown, revoked, or two different keys. A request without a key is never a 401.".to_owned()),
        ("404", "not_found", "No entry has this id, or no route has this path.".to_owned()),
        ("405", "method_not_allowed", "A method that the path does not take, for example POST on a GET path.".to_owned()),
        ("413", "payload_too_large", format!("A request body above {} KiB (MCP, or a POST route).", MAX_BODY_BYTES / 1024)),
        ("429", "rate_limited", "Too many requests: wait for the seconds of the Retry-After header.".to_owned()),
        ("500", "internal_error", "The dictionary or the configuration did not load.".to_owned()),
        ("503", "unavailable", "The key check failed: retry later.".to_owned()),
    ];
    all.into_iter()
        .filter(|(status, _, _)| match (scope, *status) {
            (Scope::All, _) => true,
            (Scope::Rest { body, .. }, "413") => body,
            (Scope::Rest { query, body, .. }, "400") => query || body,
            (Scope::Rest { path, .. }, "404") => path,
            (Scope::Rest { .. }, _) => true,
        })
        .collect()
}

/// The changelog.
pub fn changelog() -> Vec<(&'static str, &'static str, Vec<String>)> {
    let notes = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let mut launch = notes(&[
        "Public launch of the Inkoranyamuga API.",
        "GET /api/terms with full-text search, domain & letter filters, pagination.",
        "GET /api/terms/:id for single-entry lookup.",
        "GET /api/domains lists every subject domain.",
    ]);
    launch.push(format!(
        "Bearer-token authentication and {LEGACY_PER_MINUTE} req/min rate limit."
    ));
    let mut upcoming = notes(&[
        "/api/v1: terms, one term, domains and translation; no key needed to start.",
        "/api/v1/find-terms, /api/v1/check-translation and /api/v1/suggest: the terms of a text, a check of the terms of a Kinyarwanda translation, and suggestions while a person types.",
        "MCP and UTCP for agents, an A2A agent card, llms.txt and an OpenAPI 3.1 document.",
        "Self-service keys: sign in with your email, make, replace and revoke keys.",
    ]);
    upcoming.push(format!(
        "The legacy routes keep their answers and their limit of {LEGACY_PER_MINUTE} requests per minute."
    ));
    vec![
        ("Upcoming", "v1.1.0", upcoming),
        ("2026-06-01", "v1.0.0", launch),
        (
            "2026-05-15",
            "v0.9.0 (beta)",
            notes(&[
                "Closed beta with research partners.",
                "Stabilized response shapes — no breaking changes since.",
            ]),
        ),
    ]
}

/// The agent interfaces: the paths of the registry.
pub fn interfaces() -> Vec<(&'static str, &'static str)> {
    let p = &REGISTRY.service.paths;
    vec![
        ("MCP (Streamable HTTP)", p.mcp),
        ("UTCP manual", p.utcp),
        ("A2A agent card", p.agent_card),
        ("llms.txt", p.llms),
        ("OpenAPI 3.1", p.openapi),
    ]
}

/// How to add the MCP server to a client, without and with a key.
pub fn clients(origin: &str) -> Vec<Tab> {
    let name = REGISTRY.service.name;
    let url = format!("{origin}{}", REGISTRY.service.paths.mcp);
    vec![
        tab(
            "Claude Code",
            format!("claude mcp add --transport http {name} {url}"),
        ),
        tab(
            "Claude Code with a key",
            format!(
                "claude mcp add --transport http {name} {url} \\\n  --header \"Authorization: Bearer {KEY}\""
            ),
        ),
        tab(
            "JSON config",
            format!(
                "{{\n  \"mcpServers\": {{\n    \"{name}\": {{\n      \"type\": \"http\",\n      \"url\": \"{url}\",\n      \"headers\": {{ \"Authorization\": \"Bearer {KEY}\" }}\n    }}\n  }}\n}}"
            ),
        ),
    ]
}
