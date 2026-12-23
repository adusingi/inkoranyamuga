//! Page 3, "Use the REST API": three small programs, each in JavaScript
//! and Python ([`super::programs`]). The output under each is made here
//! from the data of the tools, line by line as the programs print it.

use std::rc::Rc;

use ink_core::Index;

use super::boxes::{self, GuideBox};
use super::programs::{Call, joined, program, text};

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
            Call::Get,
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
            Call::Get,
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
            Call::Get,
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
