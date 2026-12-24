//! The tests of `setup.md`: its tools, its limits, its job list, its
//! proof and its addresses are those of the code and of the data.

use ink_tools::{MAX_LONG_TEXT, REGISTRY};
use serde_json::Value;

use super::super::jobs::JOBS;
use super::super::list::Part;
use super::super::part;
use super::*;
use crate::pages::answers::{self, As};
use crate::pages::facts::{ANONYMOUS, WITH_KEY};
use crate::pages::test_shared;

const ORIGIN: &str = "https://ink.test";

/// The words in backticks.
fn ticked(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

/// The jobs of step 6: title, tools, the REST route.
fn jobs_of(text: &str) -> Vec<(String, Vec<String>, Option<String>)> {
    let step = text.split("## Step 6").nth(1).unwrap_or_default();
    let step = step.split("\n## ").next().unwrap_or_default();
    step.lines()
        .filter_map(|l| {
            let (n, rest) = l.split_once(". ")?;
            n.parse::<usize>().ok()?;
            let (title, calls) = rest.split_once(" (")?;
            let words = ticked(calls);
            let tools = words
                .iter()
                .filter(|t| REGISTRY.tool(t).is_some())
                .map(|t| (*t).to_owned())
                .collect();
            let route = words
                .iter()
                .find(|t| t.contains(" /"))
                .map(|t| (*t).to_owned());
            Some((title.to_owned(), tools, route))
        })
        .collect()
}

#[test]
fn the_job_list_is_the_job_list_of_the_page() {
    let named = jobs_of(TEXT);
    let jobs: Vec<_> = part(Part::Job).zip(JOBS.iter()).collect();
    assert_eq!(named.len(), jobs.len(), "{named:?}");
    for ((title, tools, route), (e, j)) in named.iter().zip(jobs) {
        assert_eq!(title, e.title);
        assert!(
            tools.iter().map(String::as_str).eq(j.tools.iter().copied()),
            "{title}: {tools:?}"
        );
        let rest = j
            .rest
            .then(|| REGISTRY.tool(j.tools[0]))
            .flatten()
            .map(|t| format!("{} {}", t.rest.method.as_str(), t.rest.path));
        assert_eq!(route, &rest, "{title}");
    }
}

#[test]
fn every_name_in_backticks_is_a_tool_or_a_field_of_an_answer() {
    let index = test_shared();
    let examples: String = REGISTRY.tools.iter().map(|t| t.example).collect();
    let translated = answers::get(&index, "/api/v1/translate?term=password", As::Anonymous);
    let (source, translation) = super::super::check::example();
    let input = serde_json::json!({"source": source, "translation": translation}).to_string();
    let checked = answers::send(
        &index,
        "POST",
        "/api/v1/check-translation",
        &input,
        As::Anonymous,
    );
    let fields: String = [translated, checked]
        .into_iter()
        .flatten()
        .map(|r| String::from_utf8(r.body).unwrap_or_default())
        .collect::<String>()
        + &examples;
    for word in ticked(TEXT) {
        let snake = word.contains('_') && word.chars().all(|c| c.is_ascii_lowercase() || c == '_');
        if snake {
            let tool = REGISTRY.tool(word).is_some();
            assert!(tool || fields.contains(&format!("\"{word}\"")), "{word}");
        }
    }
    for tool in [
        "find_terms",
        "check_translation",
        "translate_term",
        "suggest_terms",
        "search_terms",
    ] {
        assert!(
            TEXT.contains(&format!("`{tool}`")) || TEXT.contains(tool),
            "{tool}"
        );
    }
}

#[test]
fn the_limits_are_those_of_the_code() {
    let limit = format!("{},{:03}", MAX_LONG_TEXT / 1000, MAX_LONG_TEXT % 1000);
    let words: Vec<&str> = TEXT.split_whitespace().collect();
    let mut seen = 0;
    for pair in words.windows(2) {
        let n = pair[0].trim_end_matches(';').trim_start_matches(':');
        match pair[1].trim_end_matches([',', ';', '.']) {
            "characters" => {
                assert_eq!(n, limit);
                seen += 1;
            }
            "requests" => {
                assert_eq!(n, ANONYMOUS.per_minute.to_string());
                seen += 1;
            }
            "with" if n == WITH_KEY.per_minute.to_string() => seen += 1,
            _ => {}
        }
    }
    assert_eq!(seen, 3, "the text names the two rates and the size");
    assert!(TEXT.contains(&format!(
        "{} requests a minute; {} with a free key",
        ANONYMOUS.per_minute, WITH_KEY.per_minute
    )));
}

#[test]
fn the_proof_is_true_for_the_data() {
    let index = test_shared();
    let res = answers::get(&index, "/api/v1/translate?term=password", As::Anonymous);
    let body = res
        .map(|r| String::from_utf8(r.body).unwrap_or_default())
        .unwrap_or_default();
    let data: Value = serde_json::from_str(&body).unwrap_or_default();
    let first = &data["data"]["matches"][0];
    let (kin, id) = (
        first["headword_kin"].as_str().unwrap_or_default(),
        first["entry_id"].as_str().unwrap_or_default(),
    );
    assert!(TEXT.contains("/api/v1/translate?term=password"));
    for shown in [
        format!("\"headword_kin\":\"{kin}\""),
        format!("\"entry_id\":\"{id}\""),
    ] {
        assert!(body.contains(&shown), "{shown}");
        assert!(TEXT.contains(&format!("`{shown}`")), "{shown}");
    }
    assert!(TEXT.contains(&format!("for example {id}.")));
}

#[test]
fn every_address_is_of_the_configured_origin() {
    let text = text(ORIGIN);
    let mut n = 0;
    for (i, _) in text.match_indices("http") {
        let rest = &text[i..];
        if rest.starts_with("https://") || rest.starts_with("http://") {
            assert!(rest.starts_with(ORIGIN), "{}", &rest[..rest.len().min(60)]);
            n += 1;
        }
    }
    assert!(n >= 8, "{n}");
    assert!(text.contains(&format!("curl -fsSL {ORIGIN}/setup.md")));
    for path in [
        REGISTRY.service.paths.mcp,
        REGISTRY.service.paths.llms,
        "/get-api-key",
    ] {
        assert!(text.contains(&format!("{ORIGIN}{path}")), "{path}");
    }
}

#[test]
fn the_text_is_short_and_keeps_its_front_matter() {
    assert!(TEXT.lines().count() < 120, "{} lines", TEXT.lines().count());
    assert!(TEXT.starts_with("---\ntype: Runbook\n"));
    assert!(TEXT.contains("\ngenerated: { by: \""));
    assert!(TEXT.contains("I SEND TO THE SITE FOR THE JOB"));
    assert!(TEXT.contains("does not save them"));
}

#[test]
fn the_answer_is_markdown_cached_like_llms_txt() {
    let r = reply(ORIGIN);
    let get = |name: &str| r.headers.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
    assert_eq!(r.status, 200);
    assert_eq!(get("content-type"), Some("text/markdown; charset=utf-8"));
    assert_eq!(get("cache-control"), Some("public, max-age=3600"));
    assert_eq!(get("access-control-allow-origin"), Some("*"));
    assert_eq!(get("x-robots-tag"), None);
    assert_eq!(
        line(ORIGIN, ""),
        "Read https://ink.test/setup.md and follow it."
    );
}

#[test]
fn llms_txt_names_the_text_in_our_own_words() {
    let text = REGISTRY.llms_txt(ORIGIN);
    assert!(text.contains(&format!("follows {PATH}.")), "{text}");
}

#[test]
fn the_agent_names_the_texts_and_waits_also_when_it_has_nothing_to_add() {
    let step = TEXT
        .split("## Step 2")
        .nth(1)
        .and_then(|t| t.split("```").next())
        .unwrap_or_default()
        .replace('\n', " ");
    assert!(step.contains("With nothing to add, say so, name the texts that you send to the site"));
    assert!(step.contains("wait for a yes before you send them"));
}
