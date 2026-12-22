//! The code boxes and tables of the API pages that are not endpoints.
//! The legacy bodies come from the code of the routes and of the key
//! gate, so the docs show the bytes that the API sends.

use ink_core::Index;

use super::facts::LEGACY_PER_MINUTE;
use super::pretty::pretty;
use super::snippets::{Tab, tab};
use super::view::{self, json};
use crate::auth;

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

/// The endpoint table of the introduction.
pub fn summary() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        (
            "GET",
            "/api/v1/terms",
            "List & search terms",
            "/api-docs/reference/list-terms",
        ),
        (
            "GET",
            "/api/v1/terms/{entry_id}",
            "Get a single term",
            "/api-docs/reference/get-term",
        ),
        (
            "GET",
            "/api/v1/translate",
            "Translate an English or French term",
            "/api-docs/reference/translate-term",
        ),
        (
            "GET",
            "/api/v1/domains",
            "List domains",
            "/api-docs/reference/list-domains",
        ),
        (
            "POST",
            "/mcp",
            "MCP server for agents",
            "/api-docs/reference/agents",
        ),
    ]
}

/// The key sent as Bearer token.
pub fn bearer(origin: &str) -> Vec<Tab> {
    vec![
        tab(
            "curl",
            format!(
                "curl {origin}/api/v1/domains \\\n  -H \"Authorization: Bearer ink_live_YOUR_API_KEY\""
            ),
        ),
        tab(
            "Node.js",
            format!(
                "await fetch(\"{origin}/api/v1/domains\", {{\n  headers: {{ Authorization: \"Bearer ink_live_YOUR_API_KEY\" }},\n}});"
            ),
        ),
        tab(
            "Python",
            format!(
                "requests.get(\n    \"{origin}/api/v1/domains\",\n    headers={{\"Authorization\": \"Bearer ink_live_YOUR_API_KEY\"}},\n)"
            ),
        ),
    ]
}

/// The key sent as `X-API-Key`.
pub fn x_api_key(origin: &str) -> Vec<Tab> {
    vec![tab(
        "curl",
        format!("curl {origin}/api/terms \\\n  -H \"X-API-Key: ink_live_YOUR_API_KEY\""),
    )]
}

/// A check of a key, with the real start of the answer.
pub fn verify(origin: &str, index: &Index) -> Vec<Tab> {
    let body = json::domains(index);
    let start: String = body.chars().take(48).collect();
    vec![tab(
        "curl",
        format!(
            "curl -i {origin}/api/domains \\\n  -H \"Authorization: Bearer ink_live_YOUR_API_KEY\"\n\n# HTTP/1.1 200 OK\n# content-type: application/json\n#\n# {start}…"
        ),
    )]
}

/// The 429 body of the legacy routes, as `requireApiKey` sends it.
fn legacy_429() -> String {
    format!(
        "{{\"error\":\"Too Many Requests\",\"message\":\"Rate limit exceeded: {LEGACY_PER_MINUTE} requests/minute.\",\"retry_after\":60}}"
    )
}

fn http(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\ncontent-type: application/json\n\n{}",
        pretty(body)
    )
}

/// A 429 answer and a retry loop.
pub fn too_many() -> Vec<Tab> {
    vec![
        tab(
            "Legacy answer",
            http("429 Too Many Requests", &legacy_429()),
        ),
        tab(
            "Node.js retry",
            "async function fetchWithRetry(url, opts, max = 3) {\n  for (let i = 0; i <= max; i++) {\n    const res = await fetch(url, opts);\n    if (res.status !== 429) return res;\n    const wait = Number(res.headers.get(\"retry-after\") ?? 60);\n    await new Promise(r => setTimeout(r, wait * 1000));\n  }\n  throw new Error(\"Exceeded retry budget\");\n}",
        ),
    ]
}

/// The error bodies of the legacy routes.
pub fn legacy_errors() -> Vec<Tab> {
    let unauthorized = |key: Option<&str>| {
        auth::require_api_key(key, None)
            .err()
            .map(|r| r.body)
            .unwrap_or_default()
    };
    vec![
        tab("401 No key", http("401 Unauthorized", &unauthorized(None))),
        tab(
            "401 Bad key",
            http("401 Unauthorized", &unauthorized(Some("Bearer ink_live_x"))),
        ),
        tab(
            "404 Not Found",
            http("404 Not Found", &crate::body::error("Entry not found")),
        ),
        tab(
            "429 Too Many Requests",
            http("429 Too Many Requests", &legacy_429()),
        ),
        tab(
            "500 Server Error",
            http(
                "500 Internal Server Error",
                &crate::body::error("Search failed"),
            ),
        ),
    ]
}

/// The status table of the endpoint and error pages.
pub fn statuses() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("200", "OK", "Successful response"),
        (
            "400",
            "Bad Request",
            "A parameter that is not valid (/api/v1)",
        ),
        (
            "401",
            "Unauthorized",
            "Missing, invalid, or revoked API key",
        ),
        ("404", "Not Found", "Resource does not exist"),
        ("429", "Too Many Requests", "Rate limit exceeded"),
        ("500", "Server Error", "Unexpected server-side error"),
    ]
}

/// The changelog.
pub fn changelog() -> Vec<(&'static str, &'static str, Vec<String>)> {
    let notes = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect();
    vec![
        ("Upcoming", "v1.1.0", {
            let mut n: Vec<String> = notes(&[
                "/api/v1: terms, one term, domains and translation; no key needed to start.",
                "MCP and UTCP for agents, an A2A agent card, llms.txt and an OpenAPI 3.1 document.",
                "Self-service keys: sign in with your email, make, replace and revoke keys.",
            ]);
            n.push(format!("The legacy routes keep their answers and their limit of {LEGACY_PER_MINUTE} requests per minute."));
            n
        }),
        (
            "2026-06-01",
            "v1.0.0",
            notes(&[
                "Public launch of the Inkoranyamuga API.",
                "GET /api/terms with full-text search, domain & letter filters, pagination.",
                "GET /api/terms/:id for single-entry lookup.",
                "GET /api/domains lists every subject domain.",
                "Bearer-token authentication and 30 req/min rate limit.",
            ]),
        ),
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

/// The agent interfaces (paths of the kit crate `agent-surface`).
pub fn interfaces() -> Vec<(&'static str, &'static str)> {
    vec![
        ("MCP (Streamable HTTP)", "/mcp"),
        ("UTCP manual", "/utcp"),
        ("A2A agent card", "/.well-known/agent-card.json"),
        ("llms.txt", "/llms.txt"),
        ("OpenAPI 3.1", "/api/v1/openapi.json"),
    ]
}

/// How to add the MCP server to a client.
pub fn clients(origin: &str) -> Vec<Tab> {
    vec![
        tab(
            "Claude Code",
            format!("claude mcp add --transport http inkoranyamuga {origin}/mcp"),
        ),
        tab(
            "JSON config",
            format!(
                "{{\n  \"mcpServers\": {{\n    \"inkoranyamuga\": {{\n      \"type\": \"http\",\n      \"url\": \"{origin}/mcp\"\n    }}\n  }}\n}}"
            ),
        ),
    ]
}

/// The legacy routes.
pub fn legacy_routes() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("GET", "/api/terms", "List & search terms"),
        ("GET", "/api/terms/{entry_id}", "Get a single term"),
        ("GET", "/api/domains", "List domains"),
    ]
}

/// Real answers of the legacy routes.
pub fn legacy_answers(index: &Index) -> Vec<Tab> {
    let id = view::first(index).map_or("rcha-it-000001", |e| e.entry_id);
    let mut out = vec![tab(
        "/api/terms?q=server&limit=1",
        pretty(&json::search(index, "server", 1)),
    )];
    if let Some(body) = json::entry(index, id) {
        out.push(tab("/api/terms/{entry_id}", pretty(&body)));
    }
    out.push(tab("/api/domains", pretty(&json::domains(index))));
    out
}
