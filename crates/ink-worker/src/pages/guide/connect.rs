//! Page 4, "Connect your agent": the MCP address, how four clients add it
//! (checked in their documentation on 2026-12-23; the links are in ticket
//! 15), questions to ask, and the tool call behind the first one.

use std::rc::Rc;

use ink_core::Index;
use ink_tools::REGISTRY;

use super::boxes::{self, Answer, GuideBox, KEY_VAR, Keep, Kind, Run};
use crate::pages::facts::{ANONYMOUS, Tier, WITH_KEY};

/// The data of page 4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connect {
    /// The MCP address.
    pub url: GuideBox,
    /// The name of the server in a client.
    pub name: &'static str,
    /// The name and the title of each tool, in the order of the registry.
    pub tools: Vec<(&'static str, &'static str)>,
    /// `claude mcp add`.
    pub claude_code: GuideBox,
    /// `claude mcp list`, and the line of the server.
    pub claude_list: GuideBox,
    /// `claude mcp remove`.
    pub claude_remove: GuideBox,
    /// `claude mcp add` with the key.
    pub claude_code_key: GuideBox,
    /// Questions for the agent.
    pub asks: Vec<GuideBox>,
    /// The tool call behind the first question, and its answer.
    pub call: GuideBox,
    /// Without a key.
    pub anonymous: Tier,
    /// With a key.
    pub with_key: Tier,
}

/// The questions: real words of the dictionary.
const ASKS: [(&str, &str); 3] = [
    (
        "ask-password",
        "Use Inkoranyamuga: what is the official Kinyarwanda term for password?",
    ),
    (
        "ask-three",
        "Use Inkoranyamuga to find the Kinyarwanda terms for network, server and database. Give the entry ID of each.",
    ),
    (
        "ask-back",
        "Use Inkoranyamuga: what does the Kinyarwanda word Mudasobwa mean in English and in French?",
    ),
];

/// The data of page 4.
pub fn connect(origin: &str, index: &Rc<Index>) -> Connect {
    let name = REGISTRY.service.name;
    let url = format!("{origin}{}", REGISTRY.service.paths.mcp);
    let body = boxes::mcp_body("translate_term", r#"{"term": "password"}"#);
    Connect {
        url: GuideBox::one("mcp-url", Run::Plain, url.clone()),
        name,
        tools: REGISTRY.tools.iter().map(|t| (t.name, t.title)).collect(),
        claude_code: GuideBox::one(
            "claude-code",
            Run::Shell,
            format!("claude mcp add --transport http {name} \\\n  {url}"),
        ),
        claude_list: GuideBox::one("claude-list", Run::Shell, "claude mcp list").answer(Some(
            Answer {
                kind: Kind::Line,
                text: format!("{name}: {url} (HTTP) - ✔ Connected"),
            },
        )),
        claude_remove: GuideBox::one(
            "claude-remove",
            Run::Shell,
            format!("claude mcp remove {name}"),
        ),
        claude_code_key: GuideBox::one(
            "claude-code-key",
            Run::Shell,
            format!(
                "claude mcp add --transport http {name} \\\n  {url} \\\n  --header \"Authorization: Bearer ${KEY_VAR}\""
            ),
        ),
        asks: ASKS
            .iter()
            .map(|(id, text)| GuideBox::one(id, Run::Ask, *text))
            .collect(),
        call: GuideBox::one("call", Run::Shell, boxes::curl_mcp(origin, &body)).answer(boxes::mcp(
            index,
            &body,
            Keep {
                fields: &[
                    "jsonrpc",
                    "id",
                    "term",
                    "entry_id",
                    "headword_kin",
                    "english_terms",
                    "french_terms",
                ],
                drop: &["content"],
            },
        )),
        anonymous: ANONYMOUS,
        with_key: WITH_KEY,
    }
}
