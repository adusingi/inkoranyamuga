//! Where the answers of the guide come from.
//!
//! The Worker shows the answers that [`super::recorded`] keeps: a guide
//! page needs neither the dictionary nor a tool call, so its first request
//! in an isolate costs about as much as a page without data. The tests
//! draw every page twice, with the recorded answers and with the tools and
//! the dictionary of the repository ([`Source::live`]), and fail when one
//! byte differs or when an answer is recorded that no page asks for.
//! `GUIDE_RECORD=1 cargo test -p ink-worker --lib guide::source` writes
//! the file again; `scripts/e2e_guide.py` compares every page with the
//! answers of a local Worker.

#[cfg(test)]
use std::cell::RefCell;
use std::rc::Rc;

use ink_core::Index;

use super::recorded::RECORDED;
use crate::pages::answers::{self, As};

/// One request of a page.
#[derive(Debug, Clone, Copy)]
pub enum Ask<'a> {
    /// `GET target`.
    Get(&'a str),
    /// `POST target` with a JSON body.
    Post(&'a str, &'a str),
    /// The MCP request with this JSON-RPC body.
    Mcp(&'a str),
}

/// The answers of the tools: recorded, or made now.
pub struct Source<'a> {
    live: Option<&'a Rc<Index>>,
    /// Every request that was asked, with its answer (for the tests).
    #[cfg(test)]
    pub(super) asked: RefCell<Vec<(String, String)>>,
}

impl<'a> Source<'a> {
    /// The recorded answers: what the Worker shows.
    pub fn recorded() -> Self {
        Self {
            live: None,
            #[cfg(test)]
            asked: RefCell::default(),
        }
    }

    /// The answers of the tools on `index`.
    #[cfg(test)]
    pub fn live(index: &'a Rc<Index>) -> Self {
        Self {
            live: Some(index),
            asked: RefCell::default(),
        }
    }

    /// The body of the answer to `ask` for `who`.
    pub fn body(&self, ask: Ask<'_>, who: As) -> Option<String> {
        let key = key(ask, who);
        let body = match self.live {
            Some(index) => {
                let res = match ask {
                    Ask::Get(target) => answers::get(index, target, who),
                    Ask::Post(target, body) => answers::send(index, "POST", target, body, who),
                    Ask::Mcp(body) => answers::mcp(index, body, who),
                }?;
                String::from_utf8(res.body).ok()?
            }
            None => (*RECORDED.iter().find(|(k, _)| *k == key)?.1).to_owned(),
        };
        #[cfg(test)]
        self.asked.borrow_mut().push((key, body.clone()));
        Some(body)
    }
}

/// The name of a request in [`RECORDED`].
fn key(ask: Ask<'_>, who: As) -> String {
    let who = match who {
        As::Key => "key",
        _ => "anonymous",
    };
    match ask {
        Ask::Get(target) => format!("GET {target} {who}"),
        Ask::Post(target, body) => format!("POST {target} {who}\n{body}"),
        Ask::Mcp(body) => format!("MCP {who}\n{body}"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{PAGES, guide_page_with};
    use super::*;
    use crate::pages::{PageRequest, test_shared};

    fn draw(source: &Source<'_>) -> Vec<String> {
        PAGES
            .iter()
            .map(|e| {
                let req = PageRequest {
                    method: "GET",
                    path: e.href,
                    query: "",
                    origin: "https://ink.test",
                };
                guide_page_with(e.page, &req, source).body
            })
            .collect()
    }

    /// The file of the recorded answers, as Rust.
    fn file(asked: &[(String, String)]) -> String {
        let mut out = String::from(
            "//! The answers of the tools that the guide shows (see `source.rs`).\n//! Written by `GUIDE_RECORD=1 cargo test -p ink-worker --lib guide::source`;\n//! do not change it by hand.\n\n/// `(request, body of the answer)`.\npub const RECORDED: &[(&str, &str)] = &[\n",
        );
        for (key, body) in asked {
            out.push_str(&format!(
                "    (\n        {key:?},\n        {body:?},\n    ),\n"
            ));
        }
        out.push_str("];\n");
        out
    }

    #[test]
    fn the_recorded_answers_are_the_answers_of_the_tools() {
        let index = test_shared();
        let live = Source::live(&index);
        let pages = draw(&live);
        let mut asked = live.asked.take();
        asked.sort();
        asked.dedup();
        if std::env::var_os("GUIDE_RECORD").is_some() {
            let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/pages/guide/recorded.rs");
            std::fs::write(path, file(&asked)).unwrap_or_else(|e| panic!("{path}: {e}"));
            return;
        }
        let stale = "the recorded answers differ from the tools: run GUIDE_RECORD=1 cargo test -p ink-worker --lib guide::source, then cargo fmt";
        let recorded: Vec<(String, String)> = RECORDED
            .iter()
            .map(|(k, b)| ((*k).to_owned(), (*b).to_owned()))
            .collect();
        assert_eq!(recorded, asked, "{stale}");
        let shown = Source::recorded();
        assert_eq!(draw(&shown), pages, "{stale}");
    }
}
