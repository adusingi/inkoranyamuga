//! The code boxes and tables of the legacy routes (`/api/terms`,
//! `/api/domains`). The bodies come from the code of the routes and of
//! the key gate, so the docs show the bytes that the API sends.

use ink_core::Index;

use super::pretty::pretty;
use super::snippets::{Tab, tab};
use super::view::{self, json};
use crate::auth;

/// The 429 body of the legacy routes, as the key gate sends it.
pub fn legacy_429() -> String {
    auth::rate_limited().body
}

/// A legacy answer as an HTTP text.
pub fn http(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\ncontent-type: application/json\n\n{}",
        pretty(body)
    )
}

/// The error bodies of the legacy routes.
pub fn legacy_errors() -> Vec<Tab> {
    vec![
        tab(
            "Legacy 401 No key",
            http("401 Unauthorized", &auth::key_required().body),
        ),
        tab(
            "Legacy 401 Bad key",
            http("401 Unauthorized", &auth::key_invalid().body),
        ),
        tab(
            "Legacy 404",
            http("404 Not Found", &crate::body::error("Entry not found")),
        ),
        tab("Legacy 429", http("429 Too Many Requests", &legacy_429())),
        tab(
            "Legacy 500",
            http(
                "500 Internal Server Error",
                &crate::body::error("Search failed"),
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
