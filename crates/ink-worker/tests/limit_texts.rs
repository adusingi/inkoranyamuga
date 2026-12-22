//! The texts of `ink-tools` for agents write the limits as words, because
//! a `&'static str` cannot hold a constant. This test keeps them equal to
//! the levels of `caller.rs` and to `ink_tools::Limits`.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use agent_surface::RestInput;
use ink_tools::{Limits, REGISTRY};
use ink_worker::caller::{ANONYMOUS, KEY};

fn search_terms() -> &'static agent_surface::ToolDef<ink_tools::Glossary> {
    REGISTRY.tool("search_terms").unwrap()
}

fn limit_param() -> agent_surface::Param {
    let RestInput::Query(params) = search_terms().rest.input else {
        panic!("search_terms takes a query");
    };
    *params.iter().find(|p| p.name == "limit").unwrap()
}

/// Every `<number> requests` and `<number> results` of `text`.
fn counts(text: &str, unit: &str) -> Vec<u32> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .windows(2)
        .filter(|w| w[1].starts_with(unit))
        .filter_map(|w| w[0].trim_start_matches('(').parse().ok())
        .collect()
}

#[test]
fn the_service_instructions_give_the_limits_of_both_callers() {
    let text = REGISTRY.service.instructions;
    assert!(
        text.contains(&format!(
            "Without a key: {} requests a minute and at most {} results a page.",
            ANONYMOUS.limit(),
            Limits::ANONYMOUS.max
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "{} requests a minute and at most {} results a page.",
            KEY.limit(),
            Limits::KEY.max
        )),
        "{text}"
    );
}

#[test]
fn the_token_help_gives_the_limits_with_a_key() {
    let text = REGISTRY.service.token.how;
    assert!(
        text.ends_with(&format!(
            "for {} requests a minute and {} results a page.",
            KEY.limit(),
            Limits::KEY.max
        )),
        "{text}"
    );
}

#[test]
fn search_terms_gives_the_result_limits_of_both_callers() {
    let both = format!(
        "{} without an API key, {} with one",
        Limits::ANONYMOUS.max,
        Limits::KEY.max
    );
    let description = search_terms().description;
    assert!(description.contains(&format!("({both})")), "{description}");
    let limit = limit_param();
    assert!(limit.description.contains(&both), "{}", limit.description);
    assert_eq!(limit.example, Limits::ANONYMOUS.default.to_string());
}

#[test]
fn the_input_schema_allows_the_largest_limit_with_a_key() {
    let schema = serde_json::to_value(search_terms().input_schema()).unwrap();
    let limit = &schema["properties"]["limit"];
    assert_eq!(limit["maximum"], Limits::KEY.max, "{schema}");
    assert_eq!(limit["minimum"], 1, "{schema}");
}

#[test]
fn no_text_names_another_number_of_requests_or_results() {
    let rates = [ANONYMOUS.limit(), KEY.limit()];
    let sizes = [Limits::ANONYMOUS.max, Limits::KEY.max];
    let mut texts = vec![REGISTRY.service.instructions, REGISTRY.service.token.how];
    for tool in REGISTRY.tools {
        texts.push(tool.description);
        let query = match tool.rest.input {
            RestInput::Query(params) => params,
            RestInput::JsonBody => &[],
        };
        texts.extend(
            tool.rest
                .path_params
                .iter()
                .chain(query)
                .map(|p| p.description),
        );
    }
    for text in texts {
        for n in counts(text, "requests") {
            assert!(rates.contains(&n), "{n} requests: {text}");
        }
        for n in counts(text, "results") {
            assert!(sizes.contains(&n), "{n} results: {text}");
        }
    }
}
