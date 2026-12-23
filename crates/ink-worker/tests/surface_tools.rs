//! The tools behind the surface: all seven through REST and MCP, the
//! dictionary loaded only for a tool call, and the configured origin.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;
mod surface_host;

use serde_json::json;
use surface_host::{Host, get, json_of, mcp_call, post};

#[test]
fn all_seven_tools_answer_through_rest_and_mcp() {
    let host = Host::new();
    let rest = [
        "/api/v1/terms?q=ordinateur",
        "/api/v1/terms/rcha-it-000988",
        "/api/v1/domains",
        "/api/v1/translate?term=computer",
        "/api/v1/suggest?prefix=pass",
    ];
    let password = json!({"text": "Enter your password to open the file."});
    let check = json!({"source": "Enter your password.", "translation": "Andika ijambo banga."});
    let requests = rest.map(get).into_iter().chain([
        post("/api/v1/find-terms", &password),
        post("/api/v1/check-translation", &check),
    ]);
    for request in requests {
        let target = request.path.clone();
        let res = host.send("203.0.113.60", request);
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
        ("find_terms", password.clone()),
        ("check_translation", check.clone()),
        ("suggest_terms", json!({"prefix":"pass"})),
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
    let found = host.send("203.0.113.60", post("/api/v1/find-terms", &password));
    let first = &json_of(&found)["data"]["terms"][0];
    assert_eq!(first["entries"][0]["headword_kin"], "Ijambo banga");
    let checked = host.send("203.0.113.60", post("/api/v1/check-translation", &check));
    assert_eq!(json_of(&checked)["data"]["terms"][0]["status"], "used");
    // A REST tool takes its own method only.
    let wrong = host.send("203.0.113.60", get("/api/v1/find-terms"));
    assert_eq!(wrong.status, 405);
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
