//! Page 1, "Start": a search on the site, the parts of an entry, and the
//! first request. The entry and the answer come from the tools.

use std::rc::Rc;

use ink_core::Index;

use super::boxes::{self, GuideBox, Keep, Run};
use crate::pages::answers::As;
use crate::pages::facts::{ANONYMOUS, Tier, WITH_KEY};

/// The word of the page.
pub const WORD: &str = "password";

/// The facts of one entry that a page names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    /// `entry_id`.
    pub id: String,
    /// The Kinyarwanda term.
    pub headword: String,
    /// The English terms, joined with ", ".
    pub english: String,
    /// The French terms, joined with ", ".
    pub french: String,
    /// The page in the book, or "–".
    pub page: String,
}

impl Facts {
    /// The facts of a `Term` of the tools (JSON).
    pub fn of(term: &serde_json::Value) -> Self {
        let text = |name: &str| term[name].as_str().unwrap_or_default().to_owned();
        let list = |name: &str| {
            term[name]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default()
        };
        Self {
            id: text("entry_id"),
            headword: text("headword_kin"),
            english: list("english_terms"),
            french: list("french_terms"),
            page: term["source_page"]
                .as_i64()
                .map_or_else(|| "–".to_owned(), |p| p.to_string()),
        }
    }
}

/// The data of page 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start {
    /// The word to search.
    pub word: &'static str,
    /// `/?q=password`.
    pub search_href: String,
    /// The first result of that search.
    pub first: Facts,
    /// The page of that entry.
    pub entry_href: String,
    /// The first request and its answer.
    pub translate: GuideBox,
    /// Without a key.
    pub anonymous: Tier,
    /// With a key.
    pub with_key: Tier,
}

/// The data of page 1, made with the dictionary.
pub fn start(origin: &str, index: &Rc<Index>) -> Start {
    let first = boxes::data(index, &format!("/api/v1/terms?q={WORD}&limit=1"))
        .map(|d| Facts::of(&d["results"][0]))
        .unwrap_or_default();
    let target = format!("/api/v1/translate?term={WORD}");
    let translate = GuideBox::one(
        "translate",
        Run::Shell,
        boxes::curl_get(origin, &target, false),
    )
    .answer(boxes::get(
        index,
        &target,
        As::Anonymous,
        Keep {
            fields: &[
                "success",
                "term",
                "entry_id",
                "headword_kin",
                "english_terms",
                "french_terms",
                "source_page",
            ],
            drop: &[],
        },
    ));
    Start {
        word: WORD,
        search_href: format!("/?q={WORD}"),
        entry_href: crate::pages::entry_path(&first.id),
        first,
        translate,
        anonymous: ANONYMOUS,
        with_key: WITH_KEY,
    }
}
