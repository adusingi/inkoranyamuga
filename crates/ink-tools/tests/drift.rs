//! Every interface lists the same seven tools with the same schemas
//! (`agent_surface::testkit::check`), and the texts say what an agent that
//! does not know Kinyarwanda needs.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use ink_tools::REGISTRY;
use serde_json::Value;

const NAMES: [&str; 7] = [
    "search_terms",
    "get_term",
    "list_domains",
    "translate_term",
    "find_terms",
    "check_translation",
    "suggest_terms",
];
const ORIGIN: &str = "https://glossary.test";

#[test]
fn the_registry_passes_the_drift_check_of_the_kit() {
    if let Err(problems) = agent_surface::testkit::check(&REGISTRY) {
        panic!("drift:\n{}", problems.join("\n"));
    }
}

fn names(list: &Value, field: &str) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|t| t[field].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn every_view_lists_the_seven_tools_in_one_order() {
    assert_eq!(names(&Value::from(REGISTRY.mcp_tools()), "name"), NAMES);
    let utcp = REGISTRY.utcp_manual(ORIGIN);
    assert_eq!(names(&utcp["tools"], "name"), NAMES);
    let card = REGISTRY.agent_card(ORIGIN);
    assert_eq!(names(&card["skills"], "id"), NAMES);
    let openapi = REGISTRY.openapi(ORIGIN);
    let mut operations = Vec::new();
    for item in openapi["paths"].as_object().unwrap().values() {
        for op in item.as_object().unwrap().values() {
            operations.push(op["operationId"].as_str().unwrap().to_owned());
        }
    }
    operations.sort();
    let mut sorted = NAMES.map(str::to_owned).to_vec();
    sorted.sort();
    assert_eq!(operations, sorted);
    let llms = REGISTRY.llms_txt(ORIGIN);
    for name in NAMES {
        assert!(llms.contains(&format!("### {name}")), "{name} in llms.txt");
    }
}

#[test]
fn the_texts_explain_the_glossary_to_an_agent_without_kinyarwanda() {
    let service = REGISTRY.service;
    let text = service.instructions;
    for needed in [
        "Kinyarwanda",
        "English",
        "French",
        "definition",
        "Rwanda Cultural Heritage Academy (RCHA)",
        "translate_term",
        "search_terms",
        "find_terms",
        "check_translation",
        "suggest_terms",
        "empty",
    ] {
        assert!(text.contains(needed), "instructions lack {needed:?}");
    }
    let translate = REGISTRY.tool("translate_term").unwrap().description;
    assert!(translate.contains("search_terms") && translate.contains("empty"));
    let search = REGISTRY.tool("search_terms").unwrap().description;
    assert!(search.contains("translate_term") && search.contains("total 0"));
    let find = REGISTRY.tool("find_terms").unwrap().description;
    assert!(find.contains("do not invent") && find.contains("check_translation"));
    let check = REGISTRY.tool("check_translation").unwrap().description;
    assert!(check.contains("does not mean that the translation is wrong"));
    assert!(check.contains("definition_kin") && check.contains("never guesses"));
    let suggest = REGISTRY.tool("suggest_terms").unwrap().description;
    assert!(suggest.contains("250 ms") && suggest.contains("get_term"));
    // A plain statement of the source: no text that implies a partnership.
    let all: Vec<&str> = REGISTRY.tools.iter().map(|t| t.description).collect();
    for text in all.iter().chain([&service.instructions, &service.summary]) {
        let lower = text.to_lowercase();
        for word in [
            "official",
            "partner",
            "endorse",
            "in collaboration",
            "on behalf",
        ] {
            assert!(!lower.contains(word), "{word:?} in {text:?}");
        }
    }
}

#[test]
fn the_card_lists_a2a_at_the_origin_and_each_skill_example_is_a_call() {
    let card = REGISTRY.agent_card(ORIGIN);
    let interfaces = card["supportedInterfaces"].as_array().unwrap();
    assert_eq!(interfaces.len(), 1, "{interfaces:?}");
    assert_eq!(interfaces[0]["url"], format!("{ORIGIN}/a2a"));
    assert_eq!(interfaces[0]["protocolBinding"], "JSONRPC");
    for skill in card["skills"].as_array().unwrap() {
        let example = skill["examples"][0].as_str().unwrap();
        let example: Value = serde_json::from_str(example).unwrap();
        assert_eq!(example["skill"], skill["id"], "{example}");
    }
}
