//! The small programs of the guide, each in JavaScript and Python. Every
//! program starts with the same head: the origin, the key from
//! [`KEY_VAR`] when it is set, and `get` (pages 3 and 5) or `post`
//! (page 5). The output under a program is made by its page from the data
//! of the tools; `scripts/e2e_guide.py` runs both programs and compares.

use serde_json::Value;

use super::boxes::{Answer, Code, GuideBox, KEY_VAR, Kind, Run};

/// The function that a program uses to call the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// `get(path)`.
    Get,
    /// `post(path, body)`: a JSON body.
    Post,
}

/// The start of every JavaScript program.
fn js_head(origin: &str, call: Call) -> String {
    let start = format!(
        "const origin = \"{origin}\";\nconst key = process.env.{KEY_VAR};\nconst headers = key ? {{ Authorization: `Bearer ${{key}}` }} : {{}};\n\n"
    );
    let function = match call {
        Call::Get => {
            "async function get(path) {\n  const res = await fetch(origin + path, { headers });\n  if (!res.ok) throw new Error(`HTTP ${res.status}`);\n  return (await res.json()).data;\n}\n\n"
        }
        Call::Post => {
            "async function post(path, body) {\n  const res = await fetch(origin + path, {\n    method: \"POST\",\n    headers: { ...headers, \"Content-Type\": \"application/json\" },\n    body: JSON.stringify(body),\n  });\n  if (!res.ok) throw new Error(`HTTP ${res.status}`);\n  return (await res.json()).data;\n}\n\n"
        }
    };
    format!("{start}{function}")
}

/// The start of every Python program. It sends its own `User-Agent`:
/// Cloudflare, in front of the site, answers `Python-urllib/…` with a 403
/// (error 1010). `wrangler dev` does not, so only a test here sees it.
fn py_head(origin: &str, call: Call) -> String {
    let start = format!(
        "import json\nimport os\nimport urllib.request\n\norigin = \"{origin}\"\nkey = os.environ.get(\"{KEY_VAR}\")\n# Name your program: the site refuses the standard name of urllib.\nheaders = {{\"User-Agent\": \"my-program/1.0\"}}\nif key:\n    headers[\"Authorization\"] = f\"Bearer {{key}}\"\n\n\n"
    );
    let function = match call {
        Call::Get => {
            "def get(path):\n    req = urllib.request.Request(origin + path, headers=headers)\n    with urllib.request.urlopen(req) as res:\n        return json.load(res)[\"data\"]\n\n\n"
        }
        Call::Post => {
            "def post(path, body):\n    req = urllib.request.Request(\n        origin + path,\n        data=json.dumps(body).encode(),\n        headers={**headers, \"Content-Type\": \"application/json\"},\n    )\n    with urllib.request.urlopen(req) as res:\n        return json.load(res)[\"data\"]\n\n\n"
        }
    };
    format!("{start}{function}")
}

/// A box with the program in both languages, and its output.
pub fn program(
    id: &'static str,
    origin: &str,
    call: Call,
    js: &str,
    py: &str,
    out: Option<String>,
) -> GuideBox {
    GuideBox {
        id,
        codes: vec![
            Code {
                label: "JavaScript",
                run: Run::Js,
                text: format!("{}{js}", js_head(origin, call)),
            },
            Code {
                label: "Python",
                run: Run::Python,
                text: format!("{}{py}", py_head(origin, call)),
            },
        ],
        answer: out.map(|text| Answer {
            kind: Kind::Text,
            text,
        }),
    }
}

/// A JSON string, or nothing.
pub fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

/// A JSON list of strings, joined with commas.
pub fn joined(v: &Value) -> String {
    v.as_array()
        .map(|a| a.iter().map(text).collect::<Vec<_>>().join(", "))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_python_program_sends_its_own_name_before_each_request() {
        for call in [Call::Get, Call::Post] {
            let head = py_head("https://ink.test", call);
            let name = head.find("headers = {\"User-Agent\": \"my-program/1.0\"}");
            let request = head.find("urllib.request.Request(");
            assert!(name.is_some() && name < request, "{head}");
            assert_eq!(head.matches("urlopen(req)").count(), 1, "{head}");
            assert!(head.contains("headers=headers") || head.contains("**headers"));
        }
    }
}
