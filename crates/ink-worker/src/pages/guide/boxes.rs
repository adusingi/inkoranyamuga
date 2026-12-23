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

use crate::pages::answers::{self, As};
use crate::pages::pretty::pretty;

/// The name of the environment variable that holds the key on every page.
pub const KEY_VAR: &str = "INK_API_KEY";

/// How the test of the guide runs a code: `sh` (bash), `js` (node, as a
/// `.mjs` file), `py` (python3, as a file), `plain` (an address or a
/// setting, compared with the configured origin), `ask` (a sentence for an
/// agent, in the text font).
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
        }
    }
}

/// One tab of a box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code {
    /// The tab name (`JavaScript`); empty for a box with one code.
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
    let res = answers::get(index, target, As::Anonymous)?;
    let mut body: serde_json::Value = serde_json::from_slice(&res.body).ok()?;
    Some(body.get_mut("data")?.take())
}

/// The field name of a pretty JSON line (`"name": …`), if it has one.
fn field(line: &str) -> Option<&str> {
    line.trim_start()
        .strip_prefix('"')
        .and_then(|rest| rest.split_once("\": "))
        .map(|(name, _)| name)
}

/// `pretty` without the lines that `keep` leaves out; each run of them is
/// one `…` line at the indent of its first line.
pub fn shorten(pretty: &str, keep: Keep) -> String {
    let lines: Vec<&str> = pretty.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut gap: Option<usize> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let indent = line.len() - line.trim_start().len();
        let opens = line.ends_with('{') || line.ends_with('[');
        let mut skip = 1;
        let gone = match field(line) {
            Some(name) if opens => {
                if keep.drop.contains(&name) {
                    // Up to the line that closes it, at the same indent.
                    skip = lines[i + 1..]
                        .iter()
                        .position(|l| {
                            l.len() - l.trim_start().len() == indent
                                && l.trim_start().starts_with(['}', ']'])
                        })
                        .map_or(lines.len() - i, |p| p + 2);
                    true
                } else {
                    false
                }
            }
            Some(name) => !keep.fields.is_empty() && !keep.fields.contains(&name),
            None => false,
        };
        if gone {
            gap.get_or_insert(indent);
        } else {
            if let Some(at) = gap.take() {
                out.push(format!("{}…", " ".repeat(at)));
            }
            out.push(line.to_owned());
        }
        i += skip;
    }
    if let Some(at) = gap {
        out.push(format!("{}…", " ".repeat(at)));
    }
    out.join("\n")
}

/// JSON text without the white space outside strings.
#[cfg(test)]
pub fn squeeze(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut in_string, mut escaped) = (false, false);
    for c in text.chars() {
        if in_string {
            out.push(c);
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

/// Whether the shown JSON answer is `full` with parts left out: the parts
/// between the `…` lines come in `full` in order, the first at its start
/// and the last at its end. The rule of `scripts/e2e_guide.py`.
#[cfg(test)]
pub fn shown_in(shown: &str, full: &str) -> bool {
    let full = squeeze(full);
    let parts: Vec<String> = shown
        .split('\n')
        .collect::<Vec<_>>()
        .split(|l| l.trim() == "…")
        .map(|p| squeeze(&p.join("\n")))
        .collect();
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else {
        return false;
    };
    if parts.len() == 1 {
        return *first == full;
    }
    if !full.starts_with(first.as_str()) || !full.ends_with(last.as_str()) {
        return false;
    }
    let mut at = first.len();
    for part in &parts[1..parts.len() - 1] {
        match full[at..].find(part.as_str()) {
            Some(p) => at += p + part.len(),
            None => return false,
        }
    }
    at <= full.len() - last.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = r#"{"a":1,"b":{"c":"x y","d":[1, 2],"e":{"f":2}},"g":[{"h":1}]}"#;

    #[test]
    fn shorten_leaves_out_fields_and_trees_and_marks_each_gap() {
        let text = pretty(FULL);
        let kept = shorten(
            &text,
            Keep {
                fields: &["c", "h"],
                drop: &["e"],
            },
        );
        assert_eq!(
            kept,
            "{\n  …\n  \"b\": {\n    \"c\": \"x y\",\n    …\n  },\n  \"g\": [\n    {\n      \"h\": 1\n    }\n  ]\n}"
        );
        assert!(shown_in(&kept, FULL), "{kept}");
        assert_eq!(shorten(&text, Keep::default()), text);
        assert!(shown_in(&text, FULL));
        let answer = Answer {
            kind: Kind::Json,
            text: kept,
        };
        assert_eq!(answer.lines()[3], ("    ", "\"c\": \"x y\","));
        assert!(answer.is_cut());
    }

    #[test]
    fn the_rule_finds_a_wrong_value_and_a_wrong_order() {
        assert!(!shown_in("{\n  \"a\": 2,\n  …\n}", FULL));
        assert!(!shown_in("{\n  …\n  \"g\": 1\n  …\n  \"a\": 1\n}", FULL));
        assert!(!shown_in("{\"a\":1}", FULL));
        assert_eq!(squeeze("{ \"a b\" : [1, 2] }"), "{\"a b\":[1,2]}");
    }

    #[test]
    fn an_mcp_body_is_json() {
        let body = mcp_body("translate_term", r#"{"term": "firewall"}"#);
        let value: serde_json::Value =
            serde_json::from_str(&body).unwrap_or_else(|e| panic!("{e}: {body}"));
        assert_eq!(value["params"]["arguments"]["term"], "firewall");
        assert!(body.lines().all(|l| l.len() < 64), "{body}");
    }
}
