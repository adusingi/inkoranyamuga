---
type: Ticket
title: "15 — A clear guide"
description: Numbered guide pages in simple English that take a reader from the first search to an agent that translates, teaches or suggests terms, with a command to copy and the real answer at each step.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["13", "14 (pages 5 and 7)"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T21:25:26+09:00" }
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

- [x] All seven pages are there, and every command on them runs against the local Worker in a test and gives
      the answer that the page shows
- [x] The menu, "Next" and "Back" give the pages in the same order (one list in the code)
- [x] The setup of each named MCP client is checked against its current official documentation (the link is in
      the outcome); a client that could not be checked is not named
- [x] Browser tests: menu, active page, section links, Copy, phone fold, no sideways scroll at 320 to 2560 px
      at A, A+ and A++
- [x] The guide is in the header, the footer and the sitemap

## Outcome

Parts A and B, branch `feat/guide`. Part A is merged into `development`; part B is on the branch, on top of
the seven tools of ticket 14.

**What is there**

- `crates/ink-worker/src/pages/guide/`: `guide::PAGES` is the one list. The menu and its numbers, "Back",
  "Next", the phone fold and the sitemap come from it. A page is an entry, its module of boxes and its
  template.
- Seven pages: `/guide` (Start), `/guide/api-key`, `/guide/rest-api`, `/guide/connect-an-agent`,
  `/guide/check-a-translation`, `/guide/explain-a-concept`, `/guide/suggest-while-typing`. Each: title, a lead
  that says what the reader gets and how long it takes, sections with a link sign (#), boxes with "Copy",
  "You see:" and the answer, bullets with a bold first word, the "Next" card and "Back".
- Every answer is an answer of the registry (`answers::get`, `send` and `mcp`, and the key caller `As::Key`);
  the output of the programs is made from the same data. A long answer leaves out lines, each gap one `…`
  line, and the page says so. Addresses use `PUBLIC_ORIGIN`.
- **Recorded answers** (`guide/source.rs`, `guide/recorded.rs`): the Worker shows recorded answers, so a
  guide page needs no dictionary and calls no tool. A test draws every page with the recorded answers and
  with the tools on `data/dictionary.json`, and fails when a byte differs or a recorded answer is not used;
  `GUIDE_RECORD=1 cargo test -p ink-worker --lib guide::source` and `cargo fmt` write the file again.
- Page 2 quotes the words of the account pages (a test reads the templates), shows `ink_live_` but never a
  key, and keeps the key in `INK_API_KEY` with `read -rs`.
- Page 4 lists the seven tools of the registry, each with its title.
- Page 5 (check a translation): three sentences for the agent, `find_terms` with "Enter your password to open
  the file.", `check_translation` with the example of the tool (Password `used` as "ijambo banga", File
  `not_found`: the translation has "dosiye", the dictionary has Ifayiro), what `used` and `not_found` mean
  (`not_found` is not "wrong"; the agent reads the definition, a person decides), the limits from
  `MAX_LONG_TEXT` and `MAX_TERMS` (2,000 characters, 50 terms; send a long text in parts), and a program in
  JavaScript and Python that checks two messages through `POST /api/v1/check-translation`.
- Page 6 uses "firewall": Indindampuzanzira, its definition in Kinyarwanda only, page 107 of the book; then
  "chatbot", which has no term, and a rule for the agent that it must not invent one.
- Page 7 (suggest while a person types): `GET /api/v1/suggest?prefix=pass&limit=3` and its answer, which
  fields to show (term, language, headword_kin, entry_id and the address `/entry/{id}`), `suggest.html` (a
  list under a text field: one request 250 ms after the last key, a late answer ignored, arrow keys, Enter,
  Escape, which also stops a waiting request), `server.mjs` (Node.js, keeps the key and sends `/suggest` to
  the API; it listens on 127.0.0.1 only, and the page says to add a sign-in or limits before a public
  address), and the limits (30 a minute
  for each visitor without a key, 120 for all the requests of a key: one key is for one tool or a small team).
  One sentence says that agents have the same tool.
- **CORS**, checked on the local Worker: the public tools answer with `Access-Control-Allow-Origin: *`; the
  preflight allows `Content-Type` and `X-Agent-Surface`, not `Authorization`. So a page of another site can
  call the API without a key, and a browser cannot send a key to it. A page opened as a file (`file://`,
  `Origin: null`) can also call an API that answers `*` (checked in Chromium). The rule did not change.
- The reference pages of `find_terms`, `check_translation` and `suggest_terms`, and the page "MCP and UTCP",
  link to pages 5 and 7.
- Look: the frame of the API pages, Hill green and white. One closed fold on a phone ("Guide 4. Connect your
  agent"). Text is at most 31rem: 77 characters a line at most, measured 75 on every page at A, A+ and A++
  (32rem gave 80 on the Linux runner). The boxes are 40rem; a whole file has its name and "Copy" in a top bar.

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
  key box with a key on its input, the Claude Code boxes of a page in one new home folder (after each `claude
  mcp add`, `claude mcp list` must say connected), and the server of page 7 with the key and the changed web
  page; the server must not answer on an address of the computer that is not loopback. Each answer is
  compared with the page.
- `src/pages/guide/page_tests.rs`: each JSON answer is the answer of the command above it; the words of page
  2 are on the account pages; one active link; no key on a page. `guide/source.rs`: the recorded answers are
  the answers of the tools. `tests/pages.rs` and `tests/docs_registry.rs` include the seven pages.
- `tests/browser/guide.test.mjs`: menu, Next and Back, section links, Copy, the phone fold, no Copy button
  without JavaScript, lines under 80 characters, no sideways scroll at 320 to 2560 px at A, A+ and A++.
  `tests/browser/guide-suggest.test.mjs`: `suggest.html` from the page, sent by a server on another origin,
  without a key: two requests for "pas" and "passw" (not one for each key), the late answer ignored, arrow
  keys, Escape, Enter opens the entry; Escape within 250 ms sends no request (with the clock of Playwright;
  this test failed before the correction).

**CPU.** Local times (`wrangler dev`, `scripts/cpu.sh`) are 3 to 7 times lower than on Cloudflare: use
them only to compare two requests on the same computer. On the preview (`wrangler tail`, commit 430a04f, a new
deployment before each pair, measured by the CTO session): a first `/api/v1/terms?q=computer` 34 and 35 ms, a
first `/guide/explain-a-concept` 56 and 56 ms, the second request of the guide page 1 to 2 ms.

The profile of a first guide request showed the reason: the page loaded the dictionary from D1 and called the
tools 3 to 6 times, and the first tool call of an isolate builds the lazy word lists of `ink-core`. The
templates, the pretty-printing and the cut cost little. With the recorded answers, a guide page does none of
this. Local, a new isolate for each first request, in turns:

| First request of an isolate | Before (12 each) | After, run 1 (12 each) | After, run 2 (12 each) |
| --- | --- | --- | --- |
| `/api/v1/terms?q=computer` | median 8.12 ms (7.48–10.85) | median 8.07 ms (6.89–20.99) | median 12.00 ms (8.12–21.70) |
| `/guide/check-a-translation` (the costliest page) | median 10.53 ms (9.88–11.81) | median 7.52 ms (5.79–16.42) | median 7.07 ms (5.80–16.03) |
| `/guide/explain-a-concept` | median 8.98 ms (8.26–10.59) | median 6.38 ms (5.38–14.08) | – |
| `/guide/rest-api` | – | median 6.12 ms (5.40–11.71) | – |
| The second request of the guide page | 0.47–0.73 ms | 0.40–0.66 ms | 0.62 ms |

The load average was 3 to 8 before and 5 to 22 after (other sessions on the computer), so the times are noisy.
In each run, a first guide page now costs less than a first search (about 0.6 to 0.9 times); before, it cost
1.1 to 1.3 times. What is left in a first guide request is mostly the first run of the Wasm entry function,
which every first request has (a split of `render` did not change it). Measure `cpuTime` on the preview
again.

**Size.** `build/index_bg.wasm`: 1,659,287 B (595,552 gzip -9) at d87fe2b (part A and ticket 14), 1,782,244 B
(623,001 gzip -9) now: part B adds 122,957 B (27,449 gzip), with two templates, the two modules and the
recorded answers.

**Gate** (ports 8881, 9381, 18281, 11281): every line 0; 291 Rust tests, e2e 74, agent 95, guide 60,
accounts 145, browser 82; the OKF check is conformant (one note: a README has no date, by the README rule).
`scripts/e2e-agent.sh` now starts the smoke runs in a new minute: the guide makes more anonymous requests,
and the local limit of 30 a minute counted them with the smoke runs (one gate run got a 429).

### Release (CTO, 2026-12-23)

Live since 21:16 (Asia/Tokyo), version `d0528ecd`, commit `5ce1927`. All eight programs of the guide run
against the live site. The preview showed one fault that `wrangler dev` cannot show: Cloudflare answers
the standard `User-Agent` of urllib with a 403 (error 1010), so the four Python programs failed. They now
send their own name, with a test. Before a release, the programs of
the guide must run against a deployed site.
