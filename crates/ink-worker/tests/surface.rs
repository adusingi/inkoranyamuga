//! The agent surface behind the limits and the keys: REST and MCP, every
//! limit, revoked, unknown and foreign keys, `X-API-Key` and `bearer` in
//! any case, the configured origin, and no dictionary load for a refused
//! request.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;

use std::cell::Cell;
use std::rc::Rc;

use agent_surface::{Request, Response};
use fakes::{Keys, Limiter, block_on, index};
use ink_core::Index;
use ink_worker::surface::serve;
use serde_json::{Value, json};

const ORIGIN: &str = "http://localhost:8791";

struct Host {
    counter: Limiter,
    keys: Keys,
    index: Rc<Index>,
    loads: Cell<usize>,
}

impl Host {
    fn new() -> Self {
        Self {
            counter: Limiter::default(),
            keys: Keys::default(),
            index: index(),
            loads: Cell::new(0),
        }
    }

    fn send_from(&self, address: &str, origin: Option<&str>, req: Request) -> Response {
        block_on(serve(
            req,
            origin,
            Some(address),
            &self.counter,
            &self.keys,
            async || {
                self.loads.set(self.loads.get() + 1);
                Some(Rc::clone(&self.index))
            },
        ))
    }

    fn send(&self, address: &str, req: Request) -> Response {
        self.send_from(address, Some(ORIGIN), req)
    }
}

/// The request as the glue builds it: the origin comes from the variable.
fn get(target: &str) -> Request {
    Request::new("GET", "", target)
}

fn mcp_call(name: &str, arguments: Value) -> Request {
    let body = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":arguments}});
    Request::new("POST", "", "/mcp")
        .with_header("content-type", "application/json")
        .with_header("accept", "application/json, text/event-stream")
        .with_header("mcp-protocol-version", "2025-06-18")
        .with_body(body.to_string())
}

fn json_of(res: &Response) -> Value {
    serde_json::from_slice(&res.body).unwrap()
}

#[test]
fn an_anonymous_caller_gets_20_results_and_30_requests_a_minute() {
    let host = Host::new();
    let res = host.send("203.0.113.10", get("/api/v1/terms?q=computer&limit=100"));
    assert_eq!(res.status, 200);
    let data = &json_of(&res)["data"];
    assert_eq!(
        (data["limit"].clone(), data["max_limit"].clone()),
        (json!(20), json!(20))
    );
    assert_eq!(data["results"].as_array().unwrap().len(), 20);
    for _ in 1..30 {
        assert_eq!(
            host.send("203.0.113.10", get("/api/v1/domains")).status,
            200
        );
    }
    let refused = host.send("203.0.113.10", get("/api/v1/domains"));
    assert_eq!(
        (refused.status, refused.header_value("retry-after")),
        (429, Some("60"))
    );
    // MCP and the documents count at the same level.
    assert_eq!(
        host.send("203.0.113.10", mcp_call("list_domains", json!({})))
            .status,
        429
    );
    assert_eq!(host.send("203.0.113.10", get("/llms.txt")).status, 429);
    // Another client is not refused.
    assert_eq!(
        host.send("203.0.113.11", get("/api/v1/domains")).status,
        200
    );
}

#[test]
fn a_key_gets_100_results_and_120_requests_a_minute() {
    let host = Host::new();
    let key = host.keys.active();
    let bearer = format!("Bearer {key}");
    let with = |r: Request| r.with_header("Authorization", &bearer);
    let res = host.send("203.0.113.20", with(get("/api/v1/terms?limit=500")));
    let data = &json_of(&res)["data"];
    assert_eq!(
        (data["limit"].clone(), data["max_limit"].clone()),
        (json!(100), json!(100))
    );
    assert_eq!(data["results"].as_array().unwrap().len(), 100);
    for _ in 1..120 {
        assert_eq!(
            host.send("203.0.113.20", with(get("/api/v1/domains")))
                .status,
            200
        );
    }
    let refused = host.send("203.0.113.20", with(get("/api/v1/domains")));
    assert_eq!(
        (refused.status, refused.header_value("retry-after")),
        (429, Some("60"))
    );
    // The key level counts the key: from another client it is refused too.
    assert_eq!(
        host.send("203.0.113.21", with(get("/api/v1/domains")))
            .status,
        429
    );
    // The anonymous level was never used.
    assert_eq!(
        host.counter
            .count_of("RATE_LIMIT_ANONYMOUS", "client:203.0.113.20"),
        0
    );
}

#[test]
fn the_outer_limit_of_300_comes_before_the_key_lookup() {
    let host = Host::new();
    for _ in 0..3 {
        let bearer = format!("Bearer {}", host.keys.active());
        for _ in 0..100 {
            let req = get("/api/v1/domains").with_header("Authorization", &bearer);
            assert_eq!(host.send("203.0.113.30", req).status, 200);
        }
    }
    let lookups = host.keys.lookups();
    let bearer = format!("Bearer {}", host.keys.active());
    let req = get("/api/v1/domains").with_header("Authorization", &bearer);
    assert_eq!(host.send("203.0.113.30", req).status, 429);
    assert_eq!(
        host.keys.lookups(),
        lookups,
        "a refused request costs no lookup"
    );
}

#[test]
fn a_key_is_read_from_bearer_in_any_case_and_from_x_api_key() {
    let host = Host::new();
    let key = host.keys.active();
    for (name, value) in [
        ("Authorization", format!("Bearer {key}")),
        ("Authorization", format!("bearer {key}")),
        ("Authorization", format!("BEARER {key}")),
        ("X-API-Key", key.clone()),
    ] {
        let res = host.send(
            "203.0.113.40",
            get("/api/v1/terms?limit=50").with_header(name, &value),
        );
        assert_eq!(json_of(&res)["data"]["limit"], 50, "{name}: {value}");
    }
}

#[test]
fn revoked_unknown_malformed_and_foreign_keys_are_refused_for_every_tool() {
    let host = Host::new();
    let revoked = host.keys.add(ink_worker::caller::APP, true);
    let foreign = host.keys.add("another-app", false);
    let unknown = Keys::default().active();
    for key in [revoked, foreign, unknown, "ink_live_short".to_owned()] {
        let bearer = format!("Bearer {key}");
        for req in [
            get("/api/v1/domains"),
            mcp_call("translate_term", json!({"term":"computer"})),
        ] {
            let res = host.send("203.0.113.50", req.with_header("Authorization", &bearer));
            assert_eq!(res.status, 401);
            assert_eq!(
                res.header_value("www-authenticate"),
                Some(ink_worker::caller::INVALID_TOKEN)
            );
        }
    }
    assert_eq!(host.loads.get(), 0, "a refused request loads no dictionary");
}

#[test]
fn all_four_tools_answer_through_rest_and_mcp() {
    let host = Host::new();
    let rest = [
        "/api/v1/terms?q=ordinateur",
        "/api/v1/terms/rcha-it-000988",
        "/api/v1/domains",
        "/api/v1/translate?term=computer",
    ];
    for target in rest {
        let res = host.send("203.0.113.60", get(target));
        assert_eq!(
            (res.status, json_of(&res)["success"].clone()),
            (200, json!(true)),
            "{target}"
        );
    }
    let calls = [
        ("search_terms", json!({"q":"ordinateur"})),
        ("get_term", json!({"id":"rcha-it-000988"})),
        ("list_domains", json!({})),
        ("translate_term", json!({"term":"Ordinateur"})),
    ];
    for (name, arguments) in calls {
        let res = host.send("203.0.113.60", mcp_call(name, arguments));
        let result = &json_of(&res)["result"];
        assert_eq!(res.status, 200, "{name}");
        assert!(
            result["isError"] != json!(true) && result["structuredContent"].is_object(),
            "{name}: {result}"
        );
    }
    let found = host.send("203.0.113.60", get("/api/v1/translate?term=computer"));
    assert_eq!(
        json_of(&found)["data"]["matches"][0]["headword_kin"],
        "Mudasobwa"
    );
}

#[test]
fn the_dictionary_is_loaded_only_for_a_tool_call() {
    let host = Host::new();
    for target in [
        "/llms.txt",
        "/utcp",
        "/api/v1/openapi.json",
        "/.well-known/agent-card.json",
        "/api/v1/nothing",
    ] {
        let res = host.send("203.0.113.70", get(target));
        assert_ne!(res.status, 500, "{target}");
    }
    assert_eq!(host.loads.get(), 0);
    host.send("203.0.113.70", get("/api/v1/domains"));
    assert_eq!(host.loads.get(), 1);
}

#[test]
fn the_links_use_the_configured_origin_and_a_missing_one_is_an_error() {
    let host = Host::new();
    let llms = host.send(
        "203.0.113.80",
        get("/llms.txt").with_header("Host", "evil.example"),
    );
    let text = String::from_utf8(llms.body).unwrap();
    assert!(text.contains("http://localhost:8791/mcp") && !text.contains("evil.example"));
    let missing = host.send_from("203.0.113.80", None, get("/llms.txt"));
    assert_eq!(missing.status, 500);
    let bad = host.send_from(
        "203.0.113.80",
        Some("http://localhost:8791/"),
        get("/llms.txt"),
    );
    assert_eq!(bad.status, 500);
}

#[test]
fn a_failed_key_lookup_is_a_503() {
    let mut host = Host::new();
    let key = host.keys.active();
    host.keys.failing = true;
    let res = host.send(
        "203.0.113.90",
        get("/api/v1/domains").with_header("X-API-Key", &key),
    );
    assert_eq!(res.status, 503);
}

#[test]
fn a_malformed_key_is_counted_at_the_outer_level() {
    let host = Host::new();
    let req = get("/api/v1/domains").with_header("X-API-Key", "ink_live_short");
    assert_eq!(host.send("203.0.113.91", req).status, 401);
    let count = host
        .counter
        .count_of("RATE_LIMIT_SITE", "client:203.0.113.91");
    assert_eq!(count, 1);
}
