//! Ticket 21: five headwords lost the fill dashes of the book. The text of
//! the book, copied with its dashes, still finds its entry first on the
//! search page, `/api/v1`, MCP and the legacy route, and `suggest` gives it.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;
mod page_host;
mod surface_host;

use ink_worker::routes::{Route, answer};
use serde_json::{Value, json};
use surface_host::{Host, get, json_of, mcp_call};

/// The text of the book and its Entry ID.
const BOOK: [(&str, &str); 5] = [
    ("Ibiro—koranabuhanga--", "rcha-it-000120"),
    ("Musomambikamakuru---ruziga", "rcha-it-001010"),
    ("Ihuzamiraba---mbonezamunyaruko------", "rcha-it-001406"),
    ("Ihuzamiyoboro---y’itumanaho", "rcha-it-001407"),
    ("Ururimi----nyubakankoranabuhanga----", "rcha-it-001604"),
];

/// `text` for a query string: each byte that is not a letter, a digit or
/// `-` as `%XX`.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn first_id(results: &Value) -> &str {
    results[0]["entry_id"].as_str().unwrap_or_default()
}

#[test]
fn the_search_page_shows_the_entry_first() {
    for (q, id) in BOOK {
        let html = page_host::get(&format!("/?q={}", encode(q))).body;
        let first = html.find("/entry/rcha-it-").unwrap();
        assert_eq!(&html[first + 7..first + 21], id, "{q}");
    }
}

#[test]
fn api_v1_mcp_and_suggest_give_the_entry_first() {
    let host = Host::new();
    for (q, id) in BOOK {
        let rest = host.send(
            "203.0.113.72",
            get(&format!("/api/v1/terms?q={}", encode(q))),
        );
        assert_eq!(first_id(&json_of(&rest)["data"]["results"]), id, "{q}");
        let mcp = host.send("203.0.113.72", mcp_call("search_terms", json!({"q": q})));
        let content = &json_of(&mcp)["result"]["structuredContent"];
        assert_eq!(first_id(&content["results"]), id, "MCP {q}");
        let res = host.send(
            "203.0.113.72",
            get(&format!("/api/v1/suggest?prefix={}", encode(q))),
        );
        let data = &json_of(&res)["data"]["suggestions"];
        assert_eq!(first_id(data), id, "suggest {q}: {data}");
    }
}

#[test]
fn the_legacy_route_finds_the_entry_first() {
    let index = page_host::index();
    for (q, id) in BOOK {
        let reply = answer(&Route::Terms(format!("q={}", encode(q))), Some(&index));
        let body: Value = serde_json::from_str(&reply.body).unwrap();
        assert_eq!(first_id(&body["data"]), id, "{q}: {body}");
    }
}
