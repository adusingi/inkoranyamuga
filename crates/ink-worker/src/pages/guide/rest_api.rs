//! Page 3, "Use the REST API": three small programs, each in JavaScript
//! and Python. The output under each is made here from the data of the
//! tools, line by line as the programs print it; `scripts/e2e_guide.py`
//! runs both programs and compares.

use std::rc::Rc;

use ink_core::Index;
use serde_json::Value;

use super::boxes::{self, Answer, Code, GuideBox, KEY_VAR, Kind, Run};

/// The data of page 3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestApi {
    /// Search.
    pub search: GuideBox,
    /// Translate.
    pub translate: GuideBox,
    /// One entry.
    pub entry: GuideBox,
}

/// The start of every JavaScript program.
fn js_head(origin: &str) -> String {
    format!(
        "const origin = \"{origin}\";\nconst key = process.env.{KEY_VAR};\nconst headers = key ? {{ Authorization: `Bearer ${{key}}` }} : {{}};\n\nasync function get(path) {{\n  const res = await fetch(origin + path, {{ headers }});\n  if (!res.ok) throw new Error(`HTTP ${{res.status}}`);\n  return (await res.json()).data;\n}}\n\n"
    )
}

/// The start of every Python program.
fn py_head(origin: &str) -> String {
    format!(
        "import json\nimport os\nimport urllib.request\n\norigin = \"{origin}\"\nkey = os.environ.get(\"{KEY_VAR}\")\nheaders = {{\"Authorization\": f\"Bearer {{key}}\"}} if key else {{}}\n\n\ndef get(path):\n    req = urllib.request.Request(origin + path, headers=headers)\n    with urllib.request.urlopen(req) as res:\n        return json.load(res)[\"data\"]\n\n\n"
    )
}

/// A box with the program in both languages and its output.
fn program(id: &'static str, origin: &str, js: &str, py: &str, out: Option<String>) -> GuideBox {
    GuideBox {
        id,
        codes: vec![
            Code {
                label: "JavaScript",
                run: Run::Js,
                text: format!("{}{js}", js_head(origin)),
            },
            Code {
                label: "Python",
                run: Run::Python,
                text: format!("{}{py}", py_head(origin)),
            },
        ],
        answer: out.map(|text| Answer {
            kind: Kind::Text,
            text,
        }),
    }
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn joined(v: &Value) -> String {
    v.as_array()
        .map(|a| a.iter().map(text).collect::<Vec<_>>().join(", "))
        .unwrap_or_default()
}

/// The search for "network", three results.
pub const SEARCH: &str = "/api/v1/terms?q=network&limit=3";
/// The translation of "server".
pub const TRANSLATE: &str = "/api/v1/translate?term=server";
/// One entry.
pub const ENTRY: &str = "/api/v1/terms/rcha-it-000988";

/// The data of page 3.
pub fn rest_api(origin: &str, index: &Rc<Index>) -> RestApi {
    let search = boxes::data(index, SEARCH).map(|d| {
        d["results"]
            .as_array()
            .map(|rows| {
                rows.iter()
                    .map(|t| {
                        format!(
                            "{} {} = {}",
                            text(&t["entry_id"]),
                            text(&t["headword_kin"]),
                            joined(&t["english_terms"])
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default()
    });
    let translate = boxes::data(index, TRANSLATE).map(|d| {
        let mut lines: Vec<String> = d["matches"]
            .as_array()
            .map(|m| {
                m.iter()
                    .map(|t| format!("{} - {}", text(&t["headword_kin"]), text(&t["domain_name"])))
                    .collect()
            })
            .unwrap_or_default();
        if lines.is_empty() {
            lines.push(text(&d["note"]).to_owned());
        }
        lines.join("\n")
    });
    let entry = boxes::data(index, ENTRY).map(|d| {
        format!(
            "{} (page {})\n{}",
            text(&d["headword_kin"]),
            d["source_page"],
            text(&d["definition_kin"])
        )
    });
    RestApi {
        search: program(
            "search",
            origin,
            &format!(
                "const data = await get(\"{SEARCH}\");\nfor (const term of data.results) {{\n  console.log(term.entry_id, term.headword_kin, \"=\", term.english_terms.join(\", \"));\n}}\n"
            ),
            &format!(
                "data = get(\"{SEARCH}\")\nfor term in data[\"results\"]:\n    english = \", \".join(term[\"english_terms\"])\n    print(term[\"entry_id\"], term[\"headword_kin\"], \"=\", english)\n"
            ),
            search,
        ),
        translate: program(
            "translate",
            origin,
            &format!(
                "const data = await get(\"{TRANSLATE}\");\nif (data.matches.length === 0) console.log(data.note);\nfor (const term of data.matches) {{\n  console.log(term.headword_kin, \"-\", term.domain_name);\n}}\n"
            ),
            &format!(
                "data = get(\"{TRANSLATE}\")\nif not data[\"matches\"]:\n    print(data[\"note\"])\nfor term in data[\"matches\"]:\n    print(term[\"headword_kin\"], \"-\", term[\"domain_name\"])\n"
            ),
            translate,
        ),
        entry: program(
            "entry",
            origin,
            &format!(
                "const term = await get(\"{ENTRY}\");\nconsole.log(term.headword_kin, `(page ${{term.source_page}})`);\nconsole.log(term.definition_kin);\n"
            ),
            &format!(
                "term = get(\"{ENTRY}\")\nprint(term[\"headword_kin\"], f\"(page {{term['source_page']}})\")\nprint(term[\"definition_kin\"])\n"
            ),
            entry,
        ),
    }
}
