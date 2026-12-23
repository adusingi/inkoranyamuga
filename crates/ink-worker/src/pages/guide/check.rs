//! Page 5, "Check a translation": questions for the agent, the calls of
//! `find_terms` and `check_translation` and their answers, what `used` and
//! `not_found` mean, the limits of the text, and a program that checks the
//! messages of a piece of software.

use std::rc::Rc;

use ink_core::Index;
use ink_tools::{MAX_LONG_TEXT, MAX_TERMS, REGISTRY};
use serde_json::Value;

use super::boxes::{self, GuideBox, Keep, Run};
use super::programs::{Call, joined, program, text};

/// The data of page 5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// Questions for the agent.
    pub asks: Vec<GuideBox>,
    /// The call of `find_terms`, and its answer.
    pub find: GuideBox,
    /// The call of `check_translation` with its example, and its answer.
    pub check: GuideBox,
    /// A term of the example that the translation has: the term and the
    /// words of the translation.
    pub used: Option<(String, String)>,
    /// A term of the example that the translation does not have: the term
    /// and its Kinyarwanda headword.
    pub not_found: Option<(String, String)>,
    /// The longest text, in characters ("2,000").
    pub max_text: String,
    /// The most terms in one answer.
    pub max_terms: usize,
    /// The program that checks several messages, and its output.
    pub messages: GuideBox,
}

/// The text of the call of `find_terms`.
pub const TEXT: &str = "Enter your password to open the file.";

/// A text with four terms, for a question.
const LONGER: &str = "Save the file on the server before you restart the computer.";

/// A translation that uses a synonym of the dictionary.
const SYNONYM: (&str, &str) = ("Click the print button.", "Kanda kuri incapisho.");

const CHECK_PATH: &str = "/api/v1/check-translation";

/// `source` and `translation` of the example of `check_translation`.
fn example() -> (String, String) {
    let input = REGISTRY
        .tool("check_translation")
        .map(|t| t.example_input())
        .unwrap_or_default();
    (
        text(&input["source"]).to_owned(),
        text(&input["translation"]).to_owned(),
    )
}

/// 2000 as "2,000".
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The first term of the answer with `status`, and the field `field` of
/// it.
fn first_with(
    answer: &Value,
    status: &str,
    field: impl Fn(&Value) -> String,
) -> Option<(String, String)> {
    let terms = answer["terms"].as_array()?;
    let t = terms.iter().find(|t| t["status"] == status)?;
    Some((text(&t["term"]).to_owned(), field(t)))
}

/// The data of page 5.
pub fn check(origin: &str, index: &Rc<Index>) -> Check {
    let (source, translation) = example();
    let asks = [
        (
            "ask-check",
            format!(
                "Use Inkoranyamuga to check the IT terms of my translation. English: \"{source}\" Kinyarwanda: \"{translation}\""
            ),
        ),
        (
            "ask-find",
            format!(
                "Use Inkoranyamuga to find the IT terms in this text, and give the official Kinyarwanda term of each: \"{LONGER}\""
            ),
        ),
        (
            "ask-synonym",
            format!(
                "Use Inkoranyamuga: does my translation use the official terms? English: \"{}\" Kinyarwanda: \"{}\"",
                SYNONYM.0, SYNONYM.1
            ),
        ),
    ];
    let find = boxes::mcp_body_fields("find_terms", &[("text", TEXT)]);
    let checked = boxes::mcp_body_fields(
        "check_translation",
        &[("source", &source), ("translation", &translation)],
    );
    let answer = boxes::post_data(
        index,
        CHECK_PATH,
        &serde_json::json!({ "source": source, "translation": translation }).to_string(),
    )
    .unwrap_or_default();
    Check {
        asks: asks
            .into_iter()
            .map(|(id, text)| GuideBox::one(id, Run::Ask, text))
            .collect(),
        find: GuideBox::one("find", Run::Shell, boxes::curl_mcp(origin, &find)).answer(boxes::mcp(
            index,
            &find,
            Keep {
                fields: &["term", "entry_id", "headword_kin", "source_page", "total"],
                drop: &["content"],
            },
        )),
        check: GuideBox::one("check", Run::Shell, boxes::curl_mcp(origin, &checked)).answer(
            boxes::mcp(
                index,
                &checked,
                Keep {
                    fields: &[
                        "term",
                        "headwords",
                        "status",
                        "used_as",
                        "total",
                        "used",
                        "not_found",
                    ],
                    drop: &["content", "entries"],
                },
            ),
        ),
        used: first_with(&answer, "used", |t| text(&t["used_as"]).to_owned()),
        not_found: first_with(&answer, "not_found", |t| joined(&t["headwords"])),
        max_text: thousands(MAX_LONG_TEXT),
        max_terms: MAX_TERMS,
        messages: messages(origin, index, [(&source, &translation), SYNONYM]),
    }
}

/// The program that checks two messages, and the lines that it prints.
fn messages(origin: &str, index: &Rc<Index>, pairs: [(&str, &str); 2]) -> GuideBox {
    let out: Option<Vec<String>> = pairs
        .iter()
        .map(|(source, translation)| {
            let body = serde_json::json!({ "source": source, "translation": translation });
            let data = boxes::post_data(index, CHECK_PATH, &body.to_string())?;
            Some(
                data["terms"]
                    .as_array()?
                    .iter()
                    .map(|t| {
                        format!(
                            "{} {} = {}",
                            text(&t["status"]),
                            text(&t["term"]),
                            joined(&t["headwords"])
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        })
        .collect();
    let list = |open: &str, close: &str| {
        pairs
            .iter()
            .map(|(s, t)| {
                format!(
                    "  {open}{},\n   {}{close},\n",
                    Value::from(*s),
                    Value::from(*t)
                )
            })
            .collect::<String>()
    };
    program(
        "messages",
        origin,
        Call::Post,
        &format!(
            "const messages = [\n{}];\n\nfor (const [source, translation] of messages) {{\n  const data = await post(\"{CHECK_PATH}\", {{ source, translation }});\n  for (const t of data.terms) {{\n    console.log(t.status, t.term, \"=\", t.headwords.join(\", \"));\n  }}\n}}\n",
            list("[", "]")
        ),
        &format!(
            "messages = [\n{}]\n\nfor source, translation in messages:\n    body = {{\"source\": source, \"translation\": translation}}\n    data = post(\"{CHECK_PATH}\", body)\n    for t in data[\"terms\"]:\n        print(t[\"status\"], t[\"term\"], \"=\", \", \".join(t[\"headwords\"]))\n",
            list("(", ")")
        ),
        out.map(|lines| lines.join("\n")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_has_its_commas() {
        assert_eq!(thousands(2000), "2,000");
        assert_eq!(thousands(50), "50");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }

    #[test]
    fn the_example_shows_a_used_and_a_not_found_term() {
        let page = check("https://ink.test", &crate::pages::test_shared());
        assert!(page.used.is_some(), "a used term");
        assert!(page.not_found.is_some(), "a not_found term");
        let shown = page
            .check
            .answer
            .clone()
            .map(|a| a.text)
            .unwrap_or_default();
        assert!(shown.contains("\"status\": \"used\""), "{shown}");
        assert!(shown.contains("\"status\": \"not_found\""), "{shown}");
        for b in [&page.find, &page.check] {
            assert_eq!(
                b.codes[0].text.matches('\'').count(),
                2,
                "only the shell quotes"
            );
        }
    }
}
