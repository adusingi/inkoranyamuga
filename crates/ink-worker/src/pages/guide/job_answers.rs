//! The real answer of each job: the calls of the tools, made by the code
//! of the tools and recorded ([`super::source`]), shown as rows of terms.
//! No Kinyarwanda word is typed here: every one comes from an answer.
//! `scripts/e2e_guide.py` makes each call again on a local Worker and
//! finds each term and entry ID of the rows in its answer.

use agent_surface::RestInput;
use ink_tools::REGISTRY;
use serde_json::{Value, json};

use super::check::{LONGER, example};
use super::explain;
use super::jobs::Job;
use super::list::Guide;
use super::source::{Ask, Source};
use super::start::WORD;
use crate::pages::answers::As;

/// One call of a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The tool.
    pub tool: &'static str,
    /// Its arguments, as compact JSON (`data-args`).
    pub args: String,
    /// The call as the page shows it.
    pub shown: String,
}

/// One term of an answer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    /// The English term, or what was asked.
    pub en: String,
    /// The official Kinyarwanda term.
    pub kin: String,
    /// The entry ID.
    pub id: String,
    /// A short note: a synonym, a status.
    pub note: String,
}

/// The real answer of one job.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    /// The calls.
    pub calls: Vec<Call>,
    /// The terms.
    pub rows: Vec<Row>,
    /// A definition, quoted as the answer has it.
    pub quote: String,
    /// A sentence after the rows.
    pub after: String,
}

/// The words of the word list.
pub const WORDS: [&str; 3] = ["network", "server", "database"];

/// The word that has no entry in the text of the first job.
const NO_ENTRY: &str = "restart";

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}

fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

/// The synonyms of an entry without their pronunciation: "Ifayiro
/// (ifayîro)." gives "Ifayiro".
fn also(entry: &Value) -> String {
    let names: Vec<&str> = entry["synonym_kin"]
        .as_str()
        .unwrap_or_default()
        .trim_end_matches('.')
        .split(';')
        .filter_map(|p| p.split(" (").next())
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if names.is_empty() {
        String::new()
    } else {
        format!("also: {}", names.join(", "))
    }
}

fn row(en: String, entry: &Value, note: String) -> Row {
    Row {
        en,
        kin: text(&entry["headword_kin"]),
        id: text(&entry["entry_id"]),
        note,
    }
}

/// `args` as the page shows them: `{"term": "firewall"}`.
fn spaced(args: &Value) -> String {
    let fields: Vec<String> = args
        .as_object()
        .map(|o| o.iter().map(|(k, v)| format!("{k:?}: {v}")).collect())
        .unwrap_or_default();
    format!("{{{}}}", fields.join(", "))
}

/// Calls `tool` with `args`: the call, and the data of its answer.
fn call(src: &Source<'_>, job: &Job, tool: &'static str, args: Value) -> (Call, Value) {
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": tool, "arguments": args}})
    .to_string();
    let data = src
        .body(Ask::Mcp(&body), As::Anonymous)
        .and_then(|b| serde_json::from_str::<Value>(&b).ok())
        .map(|mut v| v["result"]["structuredContent"].take())
        .unwrap_or_default();
    let rest = REGISTRY.tool(tool).map(|t| &t.rest);
    let shown = match rest {
        Some(r) if job.rest && r.method.as_str() == "GET" => {
            let names = match r.input {
                RestInput::Query(params) => params.iter().map(|p| p.name).collect(),
                RestInput::JsonBody => Vec::new(),
            };
            let query: Vec<String> = names
                .into_iter()
                .filter_map(|n| {
                    Some(format!(
                        "{n}={}",
                        args.get(n)?.to_string().trim_matches('"')
                    ))
                })
                .collect();
            format!("GET {}?{}", r.path, query.join("&"))
        }
        Some(r) if job.rest => format!("{} {}", r.method.as_str(), r.path),
        _ => format!("{tool} {}", spaced(&args)),
    };
    let args = args.to_string();
    (Call { tool, args, shown }, data)
}

/// The rows of `translate_term`.
fn translated(data: &Value) -> Vec<Row> {
    let term = text(&data["term"]);
    list(&data["matches"])
        .iter()
        .map(|e| row(term.clone(), e, also(e)))
        .collect()
}

/// The rows of `check_translation`.
fn checked(data: &Value) -> Vec<Row> {
    list(&data["terms"])
        .iter()
        .map(|t| {
            let e = &t["entries"][0];
            let note = if t["status"] == "used" {
                format!("used as \"{}\"", text(&t["used_as"]))
            } else {
                let syn = also(e);
                let base = "not found in the translation";
                if syn.is_empty() {
                    base.to_owned()
                } else {
                    format!("{base}; {syn}")
                }
            };
            row(text(&t["term"]), e, note)
        })
        .collect()
}

/// The real answer of `job`.
pub fn shown(job: &Job, src: &Source<'_>) -> Shown {
    let mut out = Shown::default();
    let mut calls = Vec::new();
    let mut ask = |tool, args| {
        let (c, data) = call(src, job, tool, args);
        calls.push(c);
        data
    };
    let (source, translation) = example();
    match job.page {
        Guide::Translate => {
            let found = ask("find_terms", json!({"text": LONGER}));
            let none = ask("translate_term", json!({"term": NO_ENTRY}));
            out.rows = list(&found["terms"])
                .iter()
                .map(|t| row(text(&t["term"]), &t["entries"][0], also(&t["entries"][0])))
                .collect();
            if list(&none["matches"]).is_empty() {
                out.after = format!(
                    "\"{NO_ENTRY}\" has no entry. The agent says so, and it invents no term."
                );
            }
        }
        Guide::CheckFile | Guide::Ci => {
            let data = ask(
                "check_translation",
                json!({"source": source, "translation": translation}),
            );
            out.rows = checked(&data);
            out.after = if job.page == Guide::Ci {
                format!(
                    "The answer counts them: \"total\": {}, \"used\": {}, \"not_found\": {}. The job prints the terms that are not found.",
                    data["total"], data["used"], data["not_found"]
                )
            } else {
                format!("The tool adds: \"{}\"", text(&data["note"]))
            };
        }
        Guide::Find => {
            let data = ask("translate_term", json!({"term": WORD}));
            out.rows = translated(&data);
            out.after = format!("Search the home page for \"{WORD}\" to see the whole entry.");
        }
        Guide::WordList => {
            for w in WORDS {
                let data = ask("translate_term", json!({"term": w}));
                out.rows.extend(translated(&data));
            }
            out.after = "The agent writes these rows into docs/glossary.md, with a link to the page of each entry.".to_owned();
        }
        Guide::Field => {
            let data = ask("suggest_terms", json!({"prefix": "pass", "limit": 3}));
            out.rows = list(&data["suggestions"])
                .iter()
                .map(|s| row(text(&s["term"]), s, text(&s["language"])))
                .collect();
            out.after = "A person types \"pass\" and sees these terms under the field.".to_owned();
        }
        _ => {
            let data = ask("translate_term", json!({"term": explain::WORD}));
            let none = ask("translate_term", json!({"term": explain::MISSING}));
            let e = &data["matches"][0];
            out.rows = vec![row(
                explain::WORD.to_owned(),
                e,
                format!("page {} of the book", e["source_page"]),
            )];
            out.quote = text(&e["definition_kin"]);
            if list(&none["matches"]).is_empty() {
                out.after = format!(
                    "For \"{}\" the answer has no entry: \"{}\"",
                    explain::MISSING,
                    text(&none["note"])
                );
            }
        }
    }
    out.calls = calls;
    out
}

#[cfg(test)]
mod tests {
    use super::super::jobs::JOBS;
    use super::*;
    use crate::pages::test_shared;

    #[test]
    fn every_job_shows_terms_of_the_dictionary_and_its_calls_use_its_tools() {
        let index = test_shared();
        let src = Source::live(&index);
        for job in &JOBS {
            let s = shown(job, &src);
            assert!(!s.rows.is_empty(), "{:?}", job.page);
            for r in &s.rows {
                assert!(r.id.starts_with("rcha-it-") && !r.kin.is_empty(), "{r:?}");
            }
            for c in &s.calls {
                assert!(
                    job.tools.contains(&c.tool),
                    "{:?} calls {}",
                    job.page,
                    c.tool
                );
            }
            assert!(!s.after.is_empty(), "{:?}", job.page);
        }
        let find = shown(&JOBS[2], &src);
        assert_eq!(
            (find.rows[0].kin.as_str(), find.rows[0].id.as_str()),
            ("Ijambo banga", "rcha-it-000286")
        );
        assert_eq!(
            shown(&JOBS[5], &src).calls[0].shown,
            "GET /api/v1/suggest?prefix=pass&limit=3"
        );
        assert_eq!(
            shown(&JOBS[4], &src).calls[0].shown,
            "POST /api/v1/check-translation"
        );
    }
}
