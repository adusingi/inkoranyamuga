//! A2A at `/a2a` (ticket 16): each of the seven tools, a text message, an
//! unknown skill, a wrong version, a key that is not valid, a caller over
//! the limit and a foreign browser origin. The output of a tool is the
//! same JSON over REST, MCP and A2A.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;
mod surface_host;

use serde_json::{Value, json};
use surface_host::{Host, a2a_call, a2a_rpc, a2a_send, get, json_of, mcp_call, post};

/// The seven tools: the A2A input and the REST request of the same call.
fn calls() -> Vec<(&'static str, Value, agent_surface::Request)> {
    let text = json!({"text": "Enter your password to open the file."});
    let check = json!({"source": "Enter your password.", "translation": "Andika ijambo banga."});
    vec![
        (
            "search_terms",
            json!({"q": "ordinateur"}),
            get("/api/v1/terms?q=ordinateur"),
        ),
        (
            "get_term",
            json!({"id": "rcha-it-000988"}),
            get("/api/v1/terms/rcha-it-000988"),
        ),
        ("list_domains", json!({}), get("/api/v1/domains")),
        (
            "translate_term",
            json!({"term": "computer"}),
            get("/api/v1/translate?term=computer"),
        ),
        (
            "find_terms",
            text.clone(),
            post("/api/v1/find-terms", &text),
        ),
        (
            "check_translation",
            check.clone(),
            post("/api/v1/check-translation", &check),
        ),
        (
            "suggest_terms",
            json!({"prefix": "pass"}),
            get("/api/v1/suggest?prefix=pass"),
        ),
    ]
}

/// The data part of the one artifact of a completed task.
fn artifact(res: &agent_surface::Response) -> Value {
    let task = &json_of(res)["result"]["task"];
    assert_eq!(task["status"]["state"], "TASK_STATE_COMPLETED", "{task}");
    task["artifacts"][0]["parts"][0]["data"].clone()
}

#[test]
fn each_tool_answers_over_a2a_with_the_json_of_rest_and_mcp() {
    let host = Host::new();
    for (skill, input, rest) in calls() {
        let a2a = host.send("203.0.113.90", a2a_call(skill, input.clone()));
        assert_eq!(a2a.status, 200, "{skill}");
        let a2a = artifact(&a2a);
        let rest = json_of(&host.send("203.0.113.91", rest))["data"].clone();
        let mcp = host.send("203.0.113.92", mcp_call(skill, input));
        let mcp = json_of(&mcp)["result"]["structuredContent"].clone();
        assert_eq!(a2a, rest, "{skill}: A2A and REST");
        assert_eq!(a2a, mcp, "{skill}: A2A and MCP");
    }
    assert_eq!(host.loads.get(), 21, "each tool call loads the dictionary");
}

#[test]
fn a_tool_error_is_a_failed_task_with_the_rest_error() {
    let host = Host::new();
    let res = host.send(
        "203.0.113.93",
        a2a_call("get_term", json!({"id": "no-such-id"})),
    );
    let task = &json_of(&res)["result"]["task"];
    assert_eq!(task["status"]["state"], "TASK_STATE_FAILED", "{task}");
    let parts = task["status"]["message"]["parts"].as_array().unwrap();
    let error = parts.iter().find_map(|p| p["data"].get("error")).unwrap();
    assert_eq!(error["code"], "not_found", "{task}");
}

#[test]
fn a_text_message_gets_the_skills_and_loads_nothing() {
    let host = Host::new();
    let res = host.send(
        "203.0.113.94",
        a2a_send(json!([{"text": "What can you do?"}])),
    );
    let text = json_of(&res)["result"]["message"]["parts"][0]["text"].clone();
    let text = text.as_str().unwrap();
    for (skill, ..) in calls() {
        assert!(text.contains(skill), "{skill} is not in {text}");
    }
    assert_eq!(host.loads.get(), 0);
}

/// The JSON-RPC error code of an answer.
fn code(res: &agent_surface::Response) -> Value {
    json_of(res)["error"]["code"].clone()
}

#[test]
fn an_unknown_skill_bad_input_and_a_wrong_version_are_errors() {
    let host = Host::new();
    let unknown = host.send("203.0.113.95", a2a_call("delete_terms", json!({})));
    assert_eq!(code(&unknown), -32602);
    assert!(
        json_of(&unknown)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("translate_term")
    );
    let bad = host.send("203.0.113.95", a2a_call("search_terms", json!({"q": 7})));
    assert_eq!(code(&bad), -32602);
    let old = a2a_call("list_domains", json!({}));
    let old = agent_surface::Request {
        headers: vec![("content-type".into(), "application/json".into())],
        ..old
    };
    assert_eq!(
        code(&host.send("203.0.113.95", old.with_header("a2a-version", "0.3"))),
        -32009
    );
    let task = host.send("203.0.113.95", a2a_rpc("GetTask", json!({"id": "t-1"})));
    assert_eq!(code(&task), -32001, "no task is stored");
}

#[test]
fn a2a_has_the_keys_the_limits_and_the_origin_rule_of_mcp() {
    let host = Host::new();
    let revoked = host.keys.add(ink_worker::caller::APP, true);
    let call = || a2a_call("list_domains", json!({}));
    let res = host.send(
        "203.0.113.96",
        call().with_header("Authorization", &format!("Bearer {revoked}")),
    );
    assert_eq!(
        (res.status, res.header_value("www-authenticate")),
        (401, Some(ink_worker::caller::INVALID_TOKEN))
    );
    let foreign = host.send(
        "203.0.113.97",
        call().with_header("Origin", "https://evil.example"),
    );
    assert_eq!(foreign.status, 403);
    // One A2A call is one request at the anonymous level, with REST.
    for _ in 0..29 {
        assert_eq!(
            host.send("203.0.113.98", get("/api/v1/domains")).status,
            200
        );
    }
    assert_eq!(host.send("203.0.113.98", call()).status, 200);
    let refused = host.send("203.0.113.98", call());
    assert_eq!(
        (refused.status, refused.header_value("retry-after")),
        (429, Some("60"))
    );
}

#[test]
fn a_key_gets_its_limits_over_a2a_and_is_marked_used() {
    let host = Host::new();
    let key = host.keys.active();
    let req = a2a_call("search_terms", json!({"q": "computer", "limit": 100}));
    let res = host.send("203.0.113.99", req.with_header("X-API-Key", &key));
    assert_eq!(artifact(&res)["limit"], 100);
    assert_eq!(host.keys.used().len(), 1);
    let anonymous = host.send(
        "203.0.113.99",
        a2a_call("search_terms", json!({"q": "computer", "limit": 100})),
    );
    assert_eq!(artifact(&anonymous)["limit"], 20);
}
