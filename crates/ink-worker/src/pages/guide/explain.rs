//! Page 6 of the ticket, "Explain a concept": questions for a teaching
//! agent, the call of `translate_term` with "firewall", the answer when the
//! dictionary has no term, and a rule for the agent.

use std::rc::Rc;

use ink_core::Index;

use super::boxes::{self, GuideBox, Keep, Run};
use super::start::Facts;

/// The word of the page.
pub const WORD: &str = "firewall";

/// A term that the dictionary does not have (a test checks it).
pub const MISSING: &str = "chatbot";

/// The data of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explain {
    /// The word.
    pub word: &'static str,
    /// Its entry.
    pub entry: Facts,
    /// Questions for the agent.
    pub asks: Vec<GuideBox>,
    /// The tool call and its answer.
    pub call: GuideBox,
    /// The word without a term.
    pub missing: &'static str,
    /// The call for it and its answer.
    pub none: GuideBox,
    /// The rule to give to the agent.
    pub rule: GuideBox,
}

const ASKS: [(&str, &str); 3] = [
    (
        "ask-firewall",
        "Use Inkoranyamuga to explain what a firewall is to a beginner. Give the official Kinyarwanda term, quote its definition, and name the page of the book.",
    ),
    (
        "ask-database",
        "Teach me the Kinyarwanda term for database with Inkoranyamuga. Quote the definition as it is, then explain it in simple English.",
    ),
    (
        "ask-quiz",
        "Make a quiz of five IT terms from Inkoranyamuga: the Kinyarwanda term is the question, the English term is the answer.",
    ),
];

const RULE: &str = "When you use Inkoranyamuga, quote the Kinyarwanda definition as it is and name the page of the book. If the dictionary has no term for a word, say so. Never invent a Kinyarwanda term.";

/// The answer fields that the page shows.
const SHOWN: Keep = Keep {
    fields: &[
        "term",
        "matches",
        "entry_id",
        "headword_kin",
        "english_terms",
        "definition_kin",
        "source_page",
        "source_year",
        "note",
    ],
    drop: &["content"],
};

/// The data of the page.
pub fn explain(origin: &str, index: &Rc<Index>) -> Explain {
    let entry = boxes::data(index, &format!("/api/v1/translate?term={WORD}"))
        .map(|d| Facts::of(&d["matches"][0]))
        .unwrap_or_default();
    let body = boxes::mcp_body("translate_term", &format!("{{\"term\": \"{WORD}\"}}"));
    let none = boxes::mcp_body("translate_term", &format!("{{\"term\": \"{MISSING}\"}}"));
    Explain {
        word: WORD,
        entry,
        asks: ASKS
            .iter()
            .map(|(id, text)| GuideBox::one(id, Run::Ask, *text))
            .collect(),
        call: GuideBox::one("call", Run::Shell, boxes::curl_mcp(origin, &body))
            .answer(boxes::mcp(index, &body, SHOWN)),
        missing: MISSING,
        none: GuideBox::one("none", Run::Shell, boxes::curl_mcp(origin, &none))
            .answer(boxes::mcp(index, &none, SHOWN)),
        rule: GuideBox::one("ask-rule", Run::Ask, RULE),
    }
}
