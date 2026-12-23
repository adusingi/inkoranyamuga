---
type: Ticket
title: "15 — A clear guide"
description: Numbered guide pages in simple English that take a reader from the first search to an agent that translates, teaches or suggests terms, with a command to copy and the real answer at each step.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["13", "14 (pages 5 and 7)"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T16:42:05+09:00" }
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
- [ ] The menu, "Next" and "Back" give the pages in the same order (one list in the code)
- [ ] The setup of each named MCP client is checked against its current official documentation (the link is in
      the outcome); a client that could not be checked is not named
- [ ] Browser tests: menu, active page, section links, Copy, phone fold, no sideways scroll at 320 to 2560 px
      at A, A+ and A++
- [ ] The guide is in the header, the footer and the sitemap
