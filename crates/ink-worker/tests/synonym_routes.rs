//! Ticket 18: a synonym is found like the headword on every route. Before
//! the ticket, "Inyoboranyandiko" was the headword of rcha-it-000032; the
//! book gives "Akamyasa" as its main term and "Inyoboranyandiko" as its
//! synonym. No other entry has this word.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;
mod page_host;
mod surface_host;

use ink_worker::routes::{Route, answer};
use serde_json::{Value, json};
use surface_host::{Host, a2a_call, get, json_of, mcp_call};

const SYNONYM: &str = "Inyoboranyandiko";
const ID: &str = "rcha-it-000032";

fn first_id(results: &Value) -> &str {
    results[0]["entry_id"].as_str().unwrap_or_default()
}

#[test]
fn the_search_page_shows_the_entry_first() {
    let html = page_host::get(&format!("/?q={SYNONYM}")).body;
    let first = html.find("/entry/rcha-it-").unwrap();
    assert_eq!(&html[first + 7..first + 21], ID);
}

#[test]
fn api_v1_mcp_and_a2a_give_the_entry_first() {
    let host = Host::new();
    let rest = host.send("203.0.113.70", get(&format!("/api/v1/terms?q={SYNONYM}")));
    assert_eq!(first_id(&json_of(&rest)["data"]["results"]), ID);
    let mcp = host.send(
        "203.0.113.70",
        mcp_call("search_terms", json!({"q": SYNONYM})),
    );
    let content = &json_of(&mcp)["result"]["structuredContent"];
    assert_eq!(first_id(&content["results"]), ID);
    let a2a = host.send(
        "203.0.113.70",
        a2a_call("search_terms", json!({"q": SYNONYM})),
    );
    assert!(json_of(&a2a).to_string().contains(ID), "{}", json_of(&a2a));
}

#[test]
fn suggest_gives_the_entry_for_the_start_of_the_synonym() {
    let host = Host::new();
    let res = host.send("203.0.113.71", get("/api/v1/suggest?prefix=Inyoboranya"));
    let data = &json_of(&res)["data"]["suggestions"];
    let ids: Vec<&str> = data
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["entry_id"].as_str())
        .collect();
    assert!(ids.contains(&ID), "{data}");
}

#[test]
fn the_legacy_route_finds_it_with_its_old_order() {
    let index = page_host::index();
    let reply = answer(&Route::Terms(format!("q={SYNONYM}")), Some(&index));
    let body: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(first_id(&body["data"]), ID, "{body}");
}
