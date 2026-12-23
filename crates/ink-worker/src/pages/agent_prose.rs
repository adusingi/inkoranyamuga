//! The parts of the page for agents (`/api-docs/reference/agents`): the
//! table of the interfaces and one A2A request with its real answer.
//! Paths come from the registry of `ink-tools`; the answer comes from the
//! registry too ([`super::answers`]), so the page shows what `/a2a` sends.

use std::rc::Rc;

use ink_core::Index;
use ink_tools::REGISTRY;

use super::answers::{self, As};
use super::snippets::{Tab, tab};

/// The A2A request of the page: `translate_term` for "computer". The task
/// and artifact identifiers of its answer are new for each page.
pub const A2A_EXAMPLE: &str = r#"{"jsonrpc":"2.0","id":1,"method":"SendMessage","params":{"message":{"messageId":"msg-1","role":"ROLE_USER","parts":[{"data":{"skill":"translate_term","input":{"term":"computer"}}}]}}}"#;

/// The agent interfaces: a name and the path of the registry.
pub fn interfaces() -> Vec<(&'static str, &'static str)> {
    let p = &REGISTRY.service.paths;
    vec![
        ("MCP (Streamable HTTP)", p.mcp),
        ("A2A 1.0 (JSON-RPC)", p.a2a),
        ("UTCP manual", p.utcp),
        ("A2A agent card", p.agent_card),
        ("llms.txt", p.llms),
        ("OpenAPI 3.1", p.openapi),
    ]
}

/// The `curl` command of [`A2A_EXAMPLE`] at `origin`.
pub fn a2a_curl(origin: &str) -> String {
    format!(
        "curl {origin}{} \\\n  -H 'Content-Type: application/json' \\\n  -H 'A2A-Version: 1.0' \\\n  --data '{A2A_EXAMPLE}'",
        REGISTRY.service.paths.a2a
    )
}

/// The request to copy, and the answer that `/a2a` gives to it now.
pub fn a2a_example(origin: &str, index: &Rc<Index>) -> Vec<Tab> {
    let mut tabs = vec![tab("Request", a2a_curl(origin))];
    if let Some(res) = answers::a2a(index, A2A_EXAMPLE, As::Anonymous) {
        tabs.push(Tab {
            label: "Answer".to_owned(),
            status: res.status.to_string(),
            code: answers::http_text(&res, "OK"),
        });
    }
    tabs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_answer_is_a_finished_task_with_mudasobwa() {
        let tabs = a2a_example("https://example.org", &crate::pages::test_shared());
        assert_eq!(tabs.len(), 2);
        assert!(
            tabs[0]
                .code
                .starts_with("curl https://example.org/a2a \\\n"),
            "{}",
            tabs[0].code
        );
        assert_eq!(tabs[1].status, "200");
        for part in ["TASK_STATE_COMPLETED", "\"headword_kin\": \"Mudasobwa\""] {
            assert!(tabs[1].code.contains(part), "{part}: {}", tabs[1].code);
        }
    }

    #[test]
    fn every_interface_is_a_path_of_the_registry() {
        let p = &REGISTRY.service.paths;
        let paths: Vec<_> = interfaces().into_iter().map(|(_, path)| path).collect();
        assert_eq!(
            paths,
            [p.mcp, p.a2a, p.utcp, p.agent_card, p.llms, p.openapi]
        );
    }
}
