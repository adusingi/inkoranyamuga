//! The keys of the agent surface: `X-API-Key` and `bearer` in any case;
//! revoked, unknown, malformed and foreign keys; a failed lookup.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;
mod surface_host;

use fakes::Keys;
use serde_json::json;
use surface_host::{Host, get, json_of, mcp_call};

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
    assert!(
        host.keys.used().is_empty(),
        "a refused key is never marked used"
    );
}

#[test]
fn an_admitted_key_is_marked_used() {
    let host = Host::new();
    let key = host.keys.active();
    let res = host.send(
        "203.0.113.41",
        get("/api/v1/domains").with_header("X-API-Key", &key),
    );
    assert_eq!(res.status, 200);
    assert_eq!(host.keys.used(), [1]);
}

#[test]
fn a_key_is_marked_used_only_after_a_success_answer() {
    let host = Host::new();
    let key = host.keys.active();
    let unknown = host.send(
        "203.0.113.42",
        get("/api/v1/nothing-here").with_header("X-API-Key", &key),
    );
    assert_eq!(unknown.status, 404);
    let foreign = host.send(
        "203.0.113.42",
        mcp_call("translate_term", json!({"term":"computer"}))
            .with_header("origin", "https://evil.example")
            .with_header("X-API-Key", &key),
    );
    assert_eq!(foreign.status, 403);
    assert!(host.keys.used().is_empty(), "a 404 or 403 marks nothing");
    let ok = host.send(
        "203.0.113.42",
        get("/api/v1/domains").with_header("X-API-Key", &key),
    );
    assert_eq!(ok.status, 200);
    assert_eq!(host.keys.used(), [1]);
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
