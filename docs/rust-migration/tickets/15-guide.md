---
type: Ticket
title: "15 — A clear guide"
description: Numbered guide pages in simple English that take a reader from the first search to an agent that translates, teaches or suggests terms, with a command to copy and the real answer at each step.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["13", "14 (pages 5 and 7)"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T17:43:38+09:00" }
---

# 15 — A clear guide

Part of [the map](../map.md). The owner asked for it on 2026-12-23, with the guide of another project as the
model: a numbered menu on the left, one big title, short steps, a box with "Copy" for each command, the
real output below it, and a card to the next page at the end.

## Why

The site has an API reference. It says what each route does, but it does not take a person by the hand: how
do I get a key, how do I connect my agent, how do I check a translation?

## Decisions

**Pages**, in this order, under `/guide`:

| # | Address | Title | The reader can then |
| --- | --- | --- | --- |
| 1 | `/guide` | Start | search a word, read an entry, and make the first request without a key |
| 2 | `/guide/api-key` | Get an API key | sign in with the code, copy the key, and use it safely |
| 3 | `/guide/rest-api` | Use the REST API | search, translate and read an entry from code |
| 4 | `/guide/connect-an-agent` | Connect your agent | add the MCP server to an agent and ask a first question |
| 5 | `/guide/check-a-translation` | Check a translation | find the official terms in a text and check a Kinyarwanda translation |
| 6 | `/guide/explain-a-concept` | Explain a concept | teach a concept with the official headword, its definition and its source |
| 7 | `/guide/suggest-while-typing` | Suggest terms while a person types | build a suggestion list in an editor |

- Pages 5 and 7 need the tools of [ticket 14](14-agent-tools.md) (`find_terms`, `check_translation`,
  `suggest_terms`). They are written when ticket 14 is merged. No page describes a tool that is not there.
- **Form of a page:** the title, one sentence that says what the reader gets and how long it takes, then
  sections. Each section is: what to do, one box with "Copy", "You see:" with the real answer, and one or two
  sentences that explain it. A link sign (#) next to each section title. "Next" (and "Back") at the end.
- **The answers are real:** the code of the tools makes them, as on the API pages, so they cannot become
  wrong. A long answer is shortened with "…" and the page says so.
- **An agent page has both ways:** the sentence that a person says to the agent ("Check this translation with
  Inkoranyamuga: …"), and the tool call behind it.
- **The look** is the look of the site: Hill green, white, the fonts and round buttons of today. The model
  gives the structure, not the colours. One dark box style for answers is allowed when its contrast passes.
- **Header:** "Guide" comes first in the menu, before "API". The menu shows the active page. On a phone the
  guide menu is a fold at the top, like the API pages, and the footer links to the guide.
- **Guide and reference do not repeat each other.** The guide links to the API pages for all parameters,
  limits and errors. The page "MCP and UTCP" keeps the addresses and the list of the tools, and links to
  guide page 4. The setup of a client moves to the guide.
- The pages work without JavaScript (only "Copy" needs it), are in the sitemap, and have a title and a
  description for search engines. `llms.txt` does not change.
- **Text:** simple and plain English, short sentences, no word that a beginner does not know without an
  explanation (API, MCP, key). The data is published by RCHA; this is an independent project.

## Done when

- [ ] All seven pages are there, and every command on them runs against the local Worker in a test and gives
      the answer that the page shows
- [x] The menu, "Next" and "Back" give the pages in the same order (one list in the code)
- [x] The setup of each named MCP client is checked against its current official documentation (the link is in
      the outcome); a client that could not be checked is not named
- [x] Browser tests: menu, active page, section links, Copy, phone fold, no sideways scroll at 320 to 2560 px
      at A, A+ and A++
- [x] The guide is in the header, the footer and the sitemap

## Outcome

Part A, branch `feat/guide` (not merged). Pages 5 and 7 wait for ticket 14; they are not shown or linked.

**What is there**

- `crates/ink-worker/src/pages/guide/`: `guide::PAGES` is the one list. The menu and its numbers, "Back",
  "Next", the phone fold and the sitemap come from it, so the five pages are numbered 1 to 5 today, and page
  5 of the ticket becomes 5 when it is added. A new page is a new entry, its module of boxes and its template.
- Five pages: `/guide` (Start), `/guide/api-key`, `/guide/rest-api`, `/guide/connect-an-agent`,
  `/guide/explain-a-concept`. Each: title, a lead that says what the reader gets and how long it takes,
  sections with a link sign (#), boxes with "Copy", "You see:" and the answer, bullets with a bold first word,
  the "Next" card and "Back".
- Every answer comes from the code: the registry makes each JSON answer (`answers::get`, and the new
  `answers::mcp` and the key caller `As::Key`); the output of the programs is made from the same data. A long
  answer leaves out lines, each gap one `…` line, and the page says so. Addresses use `PUBLIC_ORIGIN`.
- Page 2 quotes the words of the account pages (a test reads the templates), shows `ink_live_` but never a
  key, and keeps the key in `INK_API_KEY` with `read -rs`, so it is not on the screen or in the history.
- Page 6 (menu number 5) uses "firewall": Indindampuzanzira, its definition in Kinyarwanda only, page 107 of
  the book; then "chatbot", which has no term, and a rule for the agent that it must not invent one.
- Agent pages have sentences in the text font, each with "Copy", then the tool call (curl to `/mcp`) and its
  answer.
- Look: the frame of the API pages (side column, phone fold), Hill green and white. The phone fold of the
  guide and of the API pages is now one closed fold with the name and the page ("Guide 4. Connect your
  agent"): a change of the shared rule in `docs.css`. `guide.css` has only rules of the guide. Text is at
  most 32rem (under 80 characters a line, measured), the boxes 40rem. Answers are the one dark box (white on
  `--foreground`).
- "Guide" is first in the header menu and in the footer; the five pages are in the sitemap. The page "MCP and
  UTCP" keeps the addresses and the tools, and links to page 4 for the set-up of a client.

**Clients of page 4**, checked in their official documentation on 2026-12-23:

| Client | Source | On the page |
| --- | --- | --- |
| Claude Code | <https://code.claude.com/docs/en/mcp> | `claude mcp add --transport http …`, `claude mcp list`, `--header` for the key; also run by the test |
| Claude | <https://claude.com/docs/connectors/custom/add-unlisted> | Customize, Connectors, Add custom connector; the key under Request headers (`authorization`, `Bearer …`) |
| ChatGPT | <https://developers.openai.com/api/docs/guides/developer-mode> | Plugins, +, Add custom MCP server, No authentication; it has no field for a key |
| VS Code | <https://code.visualstudio.com/docs/agent-customization/mcp-servers> | MCP: Add Server, HTTP, the address; no key (its JSON format is changing, so the page does not show one) |

Cursor is not named: <https://cursor.com/docs/mcp> answered with a redirect (308) to the documentation of
another product, so its current set-up could not be checked.

**Tests**

- `scripts/e2e_guide.py` (from `scripts/e2e-agent.sh`): reads the guide pages from the sitemap of a local
  Worker and runs every box: commands in bash, the programs in node and python3 without and with a key, the
  key box with a key on its input, and the Claude Code boxes of a page in one new home folder, in order (after
  each `claude mcp add`, `claude mcp list` must say connected, also with the key header). Each answer is
  compared with the page. 41 checks.
- `src/pages/guide/page_tests.rs`: each JSON answer is the answer of the command above it; the words of page
  2 are on the account pages; one active link in the menu and in the fold; no key on a page. `tests/pages.rs`
  (security headers, CSP) and `tests/docs_registry.rs` (paths and parameters of the registry) include the
  guide.
- `tests/browser/guide.test.mjs`: menu numbers and active page, Next and Back, section links, Copy of a
  command, a tab and a sentence, the phone fold, no Copy button without JavaScript, lines under 80
  characters, no sideways scroll at 320, 390, 768, 1024, 1440 and 2560 px at A, A+ and A++.

**Size and CPU** (2026-12-23, load average 16–66 from other programs, so the times are noisy):

| What | `development` | This branch |
| --- | --- | --- |
| `build/index_bg.wasm` | 1,403,431 B, 522,188 B gzip -9 | 1,534,734 B, 551,345 B gzip -9 |
| First `/api/v1/terms?q=computer`, 12 isolates each, two turns | 7.70–19.87 ms, medians 8.42 and 14.28 | 7.48–22.27 ms, medians 10.83 and 8.67 |
| First `/guide/explain-a-concept` of a new isolate (4) | – | 9.44–12.66 ms |
| The same page warm; `/guide/rest-api` warm | – | 0.46–0.94 ms; 1.81–2.07 ms |

The Wasm grew by 131,303 B (29,157 B gzip): five templates and the boxes. The first request of an isolate
is not slower within the noise. A first request on a guide page costs about as much as a first API request
plus the page; measure again on a quiet machine before the release (Workers Free plan, 10 ms).

**Gate** (ports 8881, 9381, 18281, 11281): every line 0; 266 Rust tests, e2e 74, agent 81, guide 41,
accounts 145, browser 80.

Part B (pages 5 and 7) starts when ticket 14 is merged.
