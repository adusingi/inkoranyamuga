//! Page 7, "Suggest terms while a person types": the REST call of
//! `suggest_terms` and its answer, which fields to show, a web page with
//! a list under a text field (`tests/browser/guide-suggest.test.mjs` runs
//! it), a small server that adds the key, and the limits.

use ink_tools::{MAX_SUGGESTIONS, MIN_PREFIX};

use super::boxes::{self, GuideBox, KEY_VAR, Keep, Run};
use super::programs::text;
use super::source::Source;
use crate::pages::answers::As;
use crate::pages::facts::{ANONYMOUS, Tier, WITH_KEY};

/// The data of page 7.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggest {
    /// The call, and its answer.
    pub call: GuideBox,
    /// The first suggestion: term, headword, entry address.
    pub first: Option<(String, String, String)>,
    /// The web page.
    pub page: GuideBox,
    /// The server that adds the key.
    pub server: GuideBox,
    /// The address line of the page when the server sends the requests.
    pub own_address: &'static str,
    /// The shortest prefix.
    pub min_prefix: usize,
    /// The most suggestions.
    pub max: u32,
    /// Without a key.
    pub anonymous: Tier,
    /// With a key.
    pub with_key: Tier,
}

/// The request of the page.
pub const CALL: &str = "/api/v1/suggest?prefix=pass&limit=3";

/// The line of the web page that names the address of the API, and the
/// line that replaces it with the server (`scripts/e2e_guide.py` makes
/// the same change).
const ADDRESS: &str = "const address = origin + \"/api/v1/suggest\";";
const OWN_ADDRESS: &str = "const address = \"/suggest\";";

/// The web page: the list waits 250 ms after the last key, ignores a late
/// answer, and works with the arrow keys, Enter and Escape.
fn web_page(origin: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Suggest terms</title>
<style>
  [aria-selected="true"] {{ background: #dde8df; }}
</style>
<label for="word">Word</label>
<input id="word" role="combobox" aria-controls="list"
       aria-expanded="false" autocomplete="off">
<ul id="list" role="listbox"></ul>
<script>
const origin = "{origin}";
{ADDRESS}
const input = document.getElementById("word");
const list = document.getElementById("list");
let timer;
let asked = 0;
let active = -1;

// Ask 250 ms after the last key.
input.addEventListener("input", () => {{
  clearTimeout(timer);
  timer = setTimeout(suggest, 250);
}});

async function suggest() {{
  const mine = ++asked;
  const prefix = input.value.trim();
  if (prefix.length < {MIN_PREFIX}) return show([]);
  const q = encodeURIComponent(prefix);
  const res = await fetch(`${{address}}?prefix=${{q}}&limit=5`);
  // A later key asked again: this answer is too late.
  if (!res.ok || mine !== asked) return;
  show((await res.json()).data.suggestions);
}}

function show(suggestions) {{
  active = -1;
  list.replaceChildren(...suggestions.map((s) => {{
    const link = document.createElement("a");
    link.href = `${{origin}}/entry/${{s.entry_id}}`;
    link.textContent = `${{s.term}} → ${{s.headword_kin}}`;
    const item = document.createElement("li");
    item.setAttribute("role", "option");
    item.append(link);
    return item;
  }}));
  input.setAttribute("aria-expanded", suggestions.length > 0);
}}

input.addEventListener("keydown", (event) => {{
  const items = [...list.children];
  if (event.key === "Escape") {{
    clearTimeout(timer);
    asked++;
    show([]);
  }} else if (event.key === "Enter" && active >= 0) {{
    items[active].querySelector("a").click();
  }} else if (items.length && event.key === "ArrowDown") {{
    event.preventDefault();
    active = (active + 1) % items.length;
  }} else if (items.length && event.key === "ArrowUp") {{
    event.preventDefault();
    active = active <= 0 ? items.length - 1 : active - 1;
  }}
  items.forEach((item, i) => item.setAttribute("aria-selected", i === active));
}});
</script>
"#
    )
}

/// The server: it serves the page and sends `/suggest` to the API with
/// the key.
fn server(origin: &str) -> String {
    format!(
        r#"import {{ createServer }} from "node:http";
import {{ readFile }} from "node:fs/promises";

const api = "{origin}/api/v1/suggest";
const key = process.env.{KEY_VAR};
const port = Number(process.env.PORT ?? 8000);
if (!key) throw new Error("Set {KEY_VAR} first.");

createServer(async (req, res) => {{
  const url = new URL(req.url, "http://localhost");
  if (url.pathname === "/suggest") {{
    const answer = await fetch(api + url.search, {{
      headers: {{ Authorization: `Bearer ${{key}}` }},
    }});
    res.writeHead(answer.status, {{ "Content-Type": "application/json" }});
    res.end(await answer.text());
  }} else {{
    res.writeHead(200, {{ "Content-Type": "text/html; charset=utf-8" }});
    res.end(await readFile("suggest.html"));
  }}
}}).listen(port, "127.0.0.1");

console.log(`Open http://127.0.0.1:${{port}}`);
"#
    )
}

/// The data of page 7.
pub fn suggest(origin: &str, src: &Source<'_>) -> Suggest {
    let first = boxes::data(src, CALL).and_then(|d| {
        let s = d["suggestions"].as_array()?.first()?.clone();
        Some((
            text(&s["term"]).to_owned(),
            text(&s["headword_kin"]).to_owned(),
            format!("{origin}/entry/{}", text(&s["entry_id"])),
        ))
    });
    Suggest {
        call: GuideBox::one("call", Run::Shell, boxes::curl_get(origin, CALL, false))
            .answer(boxes::get(src, CALL, As::Anonymous, Keep::default())),
        first,
        page: GuideBox::one("suggest", Run::Html, web_page(origin)).file("suggest.html"),
        server: GuideBox::one("server", Run::Server, server(origin)).file("server.mjs"),
        own_address: OWN_ADDRESS,
        min_prefix: MIN_PREFIX,
        max: MAX_SUGGESTIONS,
        anonymous: ANONYMOUS,
        with_key: WITH_KEY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_has_the_address_line_that_the_server_replaces() {
        let page = web_page("https://ink.test");
        assert_eq!(page.matches(ADDRESS).count(), 1);
        let server = server("https://ink.test");
        assert!(server.contains("readFile(\"suggest.html\")"));
        // The server adds the key: it answers only this computer.
        assert!(server.contains(".listen(port, \"127.0.0.1\");"), "{server}");
        assert_eq!(server.matches(".listen(").count(), 1);
    }

    #[test]
    fn the_answer_is_shown_whole() {
        let page = suggest("https://ink.test", &Source::recorded());
        let shown = page.call.answer.map(|a| a.text).unwrap_or_default();
        assert!(
            !shown.contains('…') && shown.contains("\"limit\": 3"),
            "{shown}"
        );
        assert!(page.first.is_some());
    }
}
