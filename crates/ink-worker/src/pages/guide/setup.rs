//! `/setup.md`: the text that a coding agent follows to connect the
//! dictionary (`setup.md` next to this file). The line to paste of each
//! job names it. It is served as `text/markdown` with the addresses of
//! the configured origin, and with the cache rule of `llms.txt`.

use crate::pages::PageReply;
use crate::pages::headers::{Cache, Kind, headers};

/// The address of the text.
pub const PATH: &str = "/setup.md";

/// The text, with the addresses of the public site.
pub const TEXT: &str = include_str!("setup.md");

/// The origin that [`TEXT`] names; the answer names the configured one.
const PUBLIC: &str = "https://inkoranyamuga.mobayilo.com";

/// The cache rule of `llms.txt` and the other documents of the agent
/// surface (crate `agent-surface`).
const CACHE: &str = "public, max-age=3600";

/// The text for `origin`.
pub fn text(origin: &str) -> String {
    TEXT.replace(PUBLIC, origin)
}

/// The line that a reader pastes for `task` (empty: no job).
pub fn line(origin: &str, task: &str) -> String {
    let line = format!("Read {origin}{PATH} and follow it.");
    if task.is_empty() {
        line
    } else {
        format!("{line} {task}")
    }
}

/// The answer of `GET /setup.md` (the glue drops the body of a HEAD).
pub fn reply(origin: &str) -> PageReply {
    let mut h = headers(Kind::Text, Cache::Public, true);
    for (name, value) in &mut h {
        match *name {
            "content-type" => *value = "text/markdown; charset=utf-8",
            "cache-control" => *value = CACHE,
            _ => {}
        }
    }
    h.push(("access-control-allow-origin", "*"));
    PageReply {
        status: 200,
        headers: h,
        body: text(origin),
    }
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
