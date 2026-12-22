//! The limits of the agent surface: 30 requests and 20 results without a
//! key, 120 and 100 with one, and the outer limit of 300 for each client
//! before any key lookup.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;
mod surface_host;

use agent_surface::Request;
use serde_json::json;
use surface_host::{Host, get, json_of, mcp_call};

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
fn a_malformed_key_is_counted_at_the_outer_level() {
    let host = Host::new();
    let req = get("/api/v1/domains").with_header("X-API-Key", "ink_live_short");
    assert_eq!(host.send("203.0.113.91", req).status, 401);
    let count = host
        .counter
        .count_of("RATE_LIMIT_SITE", "client:203.0.113.91");
    assert_eq!(count, 1);
}
