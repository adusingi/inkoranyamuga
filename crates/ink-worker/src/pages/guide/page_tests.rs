//! The pages of the guide as the Worker draws them: each JSON answer is
//! the answer of the command above it (made again here from the command
//! text, with the rule of `scripts/e2e_guide.py`), and the words that the
//! pages quote are on the account pages.

use super::cut::shown_in;
use super::{Guide, Part, guide_page, part};
use crate::pages::answers::{self, As};
use crate::pages::{PageRequest, test_shared};

const ORIGIN: &str = "https://ink.test";

fn body(page: Guide, path: &str) -> String {
    let req = PageRequest {
        method: "GET",
        path,
        query: "",
        origin: ORIGIN,
    };
    let reply = guide_page(page, &req);
    assert_eq!(reply.status, 200, "{path}");
    reply.body
}

/// HTML text back to text.
fn unescape(text: &str) -> String {
    text.replace("&#34;", "\"")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&#60;", "<")
        .replace("&gt;", ">")
        .replace("&#62;", ">")
        .replace("&amp;", "&")
        .replace("&#38;", "&")
}

/// `(box id, command)`.
type Command = (String, String);
/// `(box id, answer kind, answer)`.
type Shown = (String, String, String);

/// The commands and the answers of a page.
fn boxes(html: &str) -> (Vec<Command>, Vec<Shown>) {
    let attr = |tag: &str, name: &str| {
        tag.split(&format!("{name}=\""))
            .nth(1)
            .and_then(|r| r.split('"').next())
            .unwrap_or_default()
            .to_owned()
    };
    let mut commands = Vec::new();
    for part in html.split("<pre class=\"command-text\"").skip(1) {
        let tag = &part[..part.find('>').unwrap_or(0)];
        let text = part
            .split("<code>")
            .nth(1)
            .and_then(|r| r.split("</code>").next());
        commands.push((attr(tag, "data-box"), unescape(text.unwrap_or_default())));
    }
    let mut shown = Vec::new();
    for part in html.split("<pre class=\"answer\"").skip(1) {
        let tag = &part[..part.find('>').unwrap_or(0)];
        let inner = part.split("</pre>").next().unwrap_or_default();
        let lines: Vec<String> = inner
            .split("<span class=\"answer-line\">")
            .skip(1)
            .map(|l| {
                let plain: String = l
                    .split('<')
                    .map(|s| s.split_once('>').map_or(s, |(_, t)| t))
                    .collect();
                unescape(&plain)
            })
            .collect();
        shown.push((
            attr(tag, "data-for"),
            attr(tag, "data-answer"),
            lines.join("\n"),
        ));
    }
    (commands, shown)
}

/// The real answer of a `curl` command of the guide.
fn real(command: &str) -> Option<String> {
    let index = test_shared();
    let who = if command.contains("Authorization: Bearer") {
        As::Key
    } else {
        As::Anonymous
    };
    let res = if let Some(body) = command.split("-d '").nth(1) {
        answers::mcp(&index, body.trim_end().trim_end_matches('\''), who)?
    } else {
        let url = command.split('"').nth(1)?;
        answers::get(&index, url.strip_prefix(ORIGIN)?, who)?
    };
    Some(String::from_utf8_lossy(&res.body).into_owned())
}

#[test]
fn every_json_answer_is_the_answer_of_its_command() {
    let mut checked = 0;
    for e in part(Part::Own) {
        let html = body(e.page, e.href);
        let (commands, shown) = boxes(&html);
        assert!(!commands.is_empty() || !shown.is_empty(), "{}", e.href);
        for (id, kind, text) in shown.iter().filter(|(_, kind, _)| kind == "json") {
            let command = commands
                .iter()
                .find(|(c, _)| c == id)
                .map(|(_, c)| c.as_str())
                .unwrap_or_else(|| panic!("{}: no command for {id} ({kind})", e.href));
            let full = real(command).unwrap_or_else(|| panic!("{}: {command}", e.href));
            assert!(
                shown_in(text, &full),
                "{} {id}:\n{text}\n\nreal: {full}",
                e.href
            );
            checked += 1;
        }
    }
    assert!(checked >= 5, "{checked}");
}

#[test]
fn every_page_has_its_title_its_menu_and_one_active_link() {
    for (i, e) in part(Part::Own).enumerate() {
        let html = body(e.page, e.href);
        assert!(html.contains(&format!("<title>{} — Inkoranyamuga guide</title>", e.title)));
        assert!(html.contains(&format!("<h1 class=\"doc-title\">{}</h1>", e.title)));
        assert_eq!(
            html.matches("aria-current=\"page\"").count(),
            2,
            "side menu and fold"
        );
        assert!(html.contains(&format!(
            "<span class=\"fold-title\">{}. {}</span>",
            i + 1,
            e.title
        )));
        assert!(html.contains("Independent project, not affiliated with RCHA."));
        for word in ["ink_live_a", "Bearer ink_live_"] {
            assert!(!html.contains(word), "{}: a key in the page", e.href);
        }
    }
}

#[test]
fn the_words_that_page_two_quotes_are_on_the_account_pages() {
    let html = body(Guide::ApiKey, "/guide/api-key");
    let account = [
        include_str!("../../../templates/get_api_key.html"),
        include_str!("../../../templates/account/code.html"),
        include_str!("../../../templates/account/keys.html"),
    ]
    .concat();
    let quoted: Vec<&str> = html
        .split("<strong class=\"strong\">")
        .skip(1)
        .filter_map(|p| p.split("</strong>").next())
        .collect();
    assert!(quoted.len() >= 7, "{quoted:?}");
    for word in quoted {
        assert!(
            account.contains(word),
            "the account pages do not say {word:?}"
        );
    }
    assert!(account.contains("6-digit code") && html.contains("6-digit code"));
}

#[test]
fn the_word_without_a_term_has_none() {
    let index = test_shared();
    let data = super::boxes::data(
        &super::source::Source::live(&index),
        &format!("/api/v1/translate?term={}", super::explain::MISSING),
    );
    assert_eq!(
        data.map(|d| d["matches"].as_array().map(Vec::len)),
        Some(Some(0))
    );
}
