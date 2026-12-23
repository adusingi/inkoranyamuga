//! The boxes of the guide: a command or a program to copy, and the answer
//! below it. Each answer is made by the registry of `ink-tools`
//! ([`crate::pages::answers`]) or from its data, so the page cannot show an
//! answer that the API does not give. A long JSON answer leaves out lines;
//! each left-out part is one `…` line, and `scripts/e2e_guide.py` checks
//! the shown lines against the answer of a local Worker in order.

use std::rc::Rc;

use agent_surface::Response;
use ink_core::Index;
use ink_tools::REGISTRY;

use super::cut::shorten;
use crate::pages::answers::{self, As};
use crate::pages::pretty::pretty;

/// The name of the environment variable that holds the key on every page.
pub const KEY_VAR: &str = "INK_API_KEY";

/// How the test of the guide runs a code: `sh` (bash), `js` (node, as a
/// `.mjs` file), `py` (python3, as a file), `plain` (an address or a
/// setting, compared with the configured origin), `ask` (a sentence for an
/// agent, in the text font), `html` (a web page; a browser test runs it)
/// and `server` (a Node.js server for that page, run with the key).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    /// A command for bash or zsh.
    Shell,
    /// A JavaScript file for Node.js.
    Js,
    /// A Python 3 file.
    Python,
    /// Text that runs nowhere: an address, a setting.
    Plain,
    /// A sentence for an agent.
    Ask,
    /// A web page, saved as a file.
    Html,
    /// A Node.js server, saved as a file next to the web page.
    Server,
}

impl Run {
    /// The value of `data-run`.
    pub fn attr(self) -> &'static str {
        match self {
            Self::Shell => "sh",
            Self::Js => "js",
            Self::Python => "py",
            Self::Plain => "plain",
            Self::Ask => "ask",
            Self::Html => "html",
            Self::Server => "server",
        }
    }
}

/// One tab of a box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    /// The tab name (`JavaScript`), or the file name of a box with one
    /// code; empty for a command.
    pub label: &'static str,
    /// How it runs.
    pub run: Run,
    /// The text to copy.
    pub text: String,
}

/// How the test compares an answer with the real output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// JSON: without the spaces between tokens, with `…` gaps.
    Json,
    /// Text: line by line, all of it.
    Text,
    /// One line of the output (the output of another program).
    Line,
}

impl Kind {
    /// The value of `data-answer`.
    pub fn attr(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Text => "text",
            Self::Line => "line",
        }
    }
}

/// The answer below a box ("You see:").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// How it is compared.
    pub kind: Kind,
    /// The text, with `…` lines where lines are left out.
    pub text: String,
}

impl Answer {
    /// Whether lines are left out.
    pub fn is_cut(&self) -> bool {
        self.text.lines().any(|l| l.trim() == "…")
    }

    /// Each line as its indent and its text, so that a long line wraps
    /// under its own start.
    pub fn lines(&self) -> Vec<(&str, &str)> {
        self.text
            .split('\n')
            .map(|l| l.split_at(l.len() - l.trim_start_matches(' ').len()))
            .collect()
    }
}

/// A box: one or more codes (tabs) and the answer of each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideBox {
    /// The id, unique on its page (the tab and answer ids).
    pub id: &'static str,
    /// The codes; the tabs of the box when there are several.
    pub codes: Vec<Code>,
    /// The answer that every code of the box gives.
    pub answer: Option<Answer>,
}

impl GuideBox {
    /// A box with one code and no answer.
    pub fn one(id: &'static str, run: Run, text: impl Into<String>) -> Self {
        Self {
            id,
            codes: vec![Code {
                label: "",
                run,
                text: text.into(),
            }],
            answer: None,
        }
    }

    /// The same box as a file with this name, shown above it.
    pub fn file(mut self, name: &'static str) -> Self {
        for code in &mut self.codes {
            code.label = name;
        }
        self
    }

    /// The same box with this answer.
    pub fn answer(mut self, answer: Option<Answer>) -> Self {
        self.answer = answer;
        self
    }

    /// Whether it is a sentence for an agent.
    pub fn is_ask(&self) -> bool {
        self.codes.first().is_some_and(|c| c.run == Run::Ask)
    }
}

/// `curl` of `GET origin+target`; with `key`, the key from [`KEY_VAR`].
pub fn curl_get(origin: &str, target: &str, key: bool) -> String {
    let mut out = format!("curl -s \"{origin}{target}\"");
    if key {
        out.push_str(&format!(" \\\n  -H \"Authorization: Bearer ${KEY_VAR}\""));
    }
    out
}

/// The MCP request that calls `tool` with `arguments` (a JSON object), as
/// it is written in the box: JSON on three lines.
pub fn mcp_body(tool: &str, arguments: &str) -> String {
    format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 1, \"method\": \"tools/call\",\n  \"params\": {{\"name\": \"{tool}\",\n             \"arguments\": {arguments}}}}}"
    )
}

/// The MCP request that calls `tool` with the text fields `args`, one
/// field on each line, for long texts. A text with `'` would end the
/// shell quotes of [`curl_mcp`], so it is not allowed (a test checks).
pub fn mcp_body_fields(tool: &str, args: &[(&str, &str)]) -> String {
    let fields: Vec<String> = args
        .iter()
        .map(|(name, value)| format!("    \"{name}\": {}", serde_json::Value::from(*value)))
        .collect();
    format!(
        "{{\"jsonrpc\": \"2.0\", \"id\": 1, \"method\": \"tools/call\",\n  \"params\": {{\"name\": \"{tool}\", \"arguments\": {{\n{}}}}}}}",
        fields.join(",\n")
    )
}

/// `curl` of the MCP request `body` to the MCP address of `origin`.
pub fn curl_mcp(origin: &str, body: &str) -> String {
    format!(
        "curl -s {origin}{} \\\n  -H \"Content-Type: application/json\" \\\n  -H \"Accept: application/json, text/event-stream\" \\\n  -d '{body}'",
        REGISTRY.service.paths.mcp
    )
}

/// The lines of a JSON answer that a box shows.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keep {
    /// The fields with a plain value that stay; empty: all of them.
    pub fields: &'static [&'static str],
    /// The fields with an object or a list as value that go, whole.
    pub drop: &'static [&'static str],
}

/// The JSON body of `res`, pretty, with the lines that `keep` leaves out.
pub fn json_answer(res: &Response, keep: Keep) -> Answer {
    let body = pretty(&String::from_utf8_lossy(&res.body));
    Answer {
        kind: Kind::Json,
        text: shorten(&body, keep),
    }
}

/// The answer of `GET target` for `who`.
pub fn get(index: &Rc<Index>, target: &str, who: As, keep: Keep) -> Option<Answer> {
    answers::get(index, target, who).map(|res| json_answer(&res, keep))
}

/// The answer of the MCP request `body`, without a key.
pub fn mcp(index: &Rc<Index>, body: &str, keep: Keep) -> Option<Answer> {
    answers::mcp(index, body, As::Anonymous).map(|res| json_answer(&res, keep))
}

/// The JSON data of `GET target` without a key: `data` of the envelope.
pub fn data(index: &Rc<Index>, target: &str) -> Option<serde_json::Value> {
    data_of(&answers::get(index, target, As::Anonymous)?)
}

/// The JSON data of `POST target` with the JSON `body`, without a key.
pub fn post_data(index: &Rc<Index>, target: &str, body: &str) -> Option<serde_json::Value> {
    data_of(&answers::send(index, "POST", target, body, As::Anonymous)?)
}

/// `data` of the envelope of `res`.
fn data_of(res: &Response) -> Option<serde_json::Value> {
    let mut body: serde_json::Value = serde_json::from_slice(&res.body).ok()?;
    Some(body.get_mut("data")?.take())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_mcp_body_is_json() {
        let body = mcp_body("translate_term", r#"{"term": "firewall"}"#);
        let value: serde_json::Value =
            serde_json::from_str(&body).unwrap_or_else(|e| panic!("{e}: {body}"));
        assert_eq!(value["params"]["arguments"]["term"], "firewall");
        assert!(body.lines().all(|l| l.len() < 64), "{body}");
        let body = mcp_body_fields(
            "check_translation",
            &[("source", "a \"b\""), ("translation", "c")],
        );
        let value: serde_json::Value =
            serde_json::from_str(&body).unwrap_or_else(|e| panic!("{e}: {body}"));
        assert_eq!(value["params"]["arguments"]["source"], "a \"b\"");
        assert_eq!(value["params"]["arguments"]["translation"], "c");
    }
}
