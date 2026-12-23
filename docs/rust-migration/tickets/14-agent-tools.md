---
type: Ticket
title: "14 — Tools for agents that translate, teach and write"
description: Three new tools on every agent interface (find the official terms in a text, check a translation, suggest terms while a person types), and a page that shows an agent how to do each job.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["12"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T21:25:26+09:00" }
---

# 14 — Tools for agents that translate, teach and write

Part of [the map](../map.md). The owner asked for it on 2026-12-23.

## Why

The owner named three jobs that an agent must be able to do with MCP and with the REST API:

1. A localisation agent checks a Kinyarwanda software translation against the official terms.
2. A teaching agent explains an IT concept with the official headword and its definition.
3. A writing tool suggests the official term while a person types.

Test on the live MCP server, 2026-12-23:

| Job | Today |
| --- | --- |
| 1 | `translate_term` and `search_terms` find nothing useful in "Enter your password to open the file" |
| 2 | Works: `translate_term` with "firewall" gives the headword, the definition and the page of the book |
| 3 | `search_terms` with "pass" gives "Iyemezamwirondoro" and "Paki", not "Ijambo banga" (password) |

## Decisions of the CTO

- **Three new tools in the one registry** (`ink-tools`), so REST, OpenAPI, MCP, UTCP, the agent card and
  `llms.txt` all get them. The search logic is in `ink-core`. The four old tools do not change.
- **`find_terms`**, `POST /api/v1/find-terms`: `text` (English or French) → every official term in it, in
  the order of the text: the words as they stand in the text, the matching term, its language, and the
  entries (an entry as `get_term` gives it).
  - Whole words only. The longest term wins ("default password", not "password"). Case, extra spaces and
    the form of the apostrophe do not count (the key of `translate`).
  - A simple plural of the last word also matches ("passwords", "files"). The answer says that it did.
  - The same term twice in the text is one result, with a count.
- **`check_translation`**, `POST /api/v1/check-translation`: `source` (English or French) and
  `translation` (Kinyarwanda) → for each official term of the source: the official headwords, and
  `status`: `used` when the translation has one of the headwords (or the synonym) as whole words, else
  `not_found`. Also the counts of both.
  - `not_found` is not "wrong". Kinyarwanda words change their form (plural, a joined vowel), and an
    English word can have another sense in the sentence. The description and a `note` say so, and ask the
    agent to look at the definition before it corrects a person. The tool never guesses a form.
- **`suggest_terms`**, `GET /api/v1/suggest?prefix=…&limit=…`: the beginning of a word in Kinyarwanda,
  English or French → at most 10 short suggestions (the term that matches, its language, the headword,
  the `entry_id`). Order: the exact term, then terms that start with the prefix, then terms with a later
  word that starts with it; shorter terms first. At least 2 characters.
- **Job 2 needs no new tool.** The new page and the service text show how to do it with `translate_term`.
- **Limits.** `text`, `source` and `translation`: at most 2,000 characters each; at most 50 terms in one
  answer, and the answer says when there are more. The request limits stay (30 a minute, 120 with a key).
  The page says that a writing tool waits until the person stops for 250 ms, and uses a key.
- **CPU.** The site stays on the Workers Free plan (10 ms). The longest allowed input must stay near the
  cost of a normal search. Measure it.
- **The page "AI agents"** (`/api-docs/agents`): the three jobs, each with one request to copy and the real
  answer, made by the code of the tools like the other examples. The REST pages get the three routes.
- The texts keep the rule: do not invent a Kinyarwanda term. The data is published by RCHA; this is an
  independent project.

## Not in this ticket

- **A2A messages.** The agent card is there, but an A2A client cannot send a message: the kit crate
  `agent-surface` does not have this interface yet. It is a request to the kit. When the kit has it, all
  tools get it at once.
- **The definitions that are cut at a page end** (about 60). They limit job 2 and get their own ticket.

## Done when

- [x] The three jobs work through MCP and REST in the end-to-end tests, with the examples above
- [x] `testkit::check` passes with seven tools; the official MCP SDK and python-utcp call the new tools
- [x] Tests: longest term, whole words, plural, apostrophes, accents, a term twice, French, an empty text, the
      limits + 1, more than 50 terms, no term, a headword inside another word, the synonym
- [x] Every one-word and many-word term of the dictionary is found by `find_terms` in a sentence, and is
      the first suggestion for its full text in `suggest_terms` (a test over the whole dictionary)
- [x] CPU of the longest input, first and warm request, in the outcome
- [x] The page and the REST pages have the new tools, and their examples are real answers

## Outcome

Branch `feat/agent-tools`, worker claude-opus-5-5, 2026-12-23. Not merged, not deployed.

### What was built

- **ink-core** (pure logic, no Worker code):
  - `words.rs` is the key of `translate` for a text, with the bytes of each key character in the text.
    The rule of each character is the one `fold` of `translate.rs`; no rule is copied. It adds three
    rules: a combining accent joins its letter, U+2010 and U+2011 are `-`, and "Pare- feu" is
    "pare-feu". A word is letters, digits and accents. `-`, `–` and `.` between two of them join a word
    ("e-mail", "2.0"). An apostrophe ends a word ("d’adresses" has "adresses").
  - `find.rs` (`find_terms`) searches the stored term order. From each word start, the range of keys
    that start with the text gets smaller at each place where a word can end. It stops when the range
    is empty. The longest whole key wins. A plural of the last word (`-s`, `-es`, `-ies`→`-y`, `-x`)
    also matches if the stem has at least 3 letters or is an acronym in capitals ("NICs"); so "its" is
    not "IT". 70 terms have another key in a text ("Pare- feu", "Tripod,", "Ambient AI:"). They are in
    a second small sorted list, made at the first call of an isolate. The stored form in D1 does not
    change.
  - `check.rs` (`check_translation`) compares the headword and the synonyms of each entry. The
    synonyms are read from `synonym_kin` without the pronunciation in brackets. They count as whole
    words; no form is guessed.
  - `suggest.rs` (`suggest`): exact term, then terms that start with the prefix (one range of the term
    order, and a read of the headwords), then terms with a later word that starts with it (a read of
    all terms, only when the first groups have fewer than `limit`). Shorter terms come first.
  - `sorted.rs`: the search in a sorted list. `key_chars` is now one hand-written iterator with the
    same rules (see CPU).
- **ink-tools**: `find_terms` (`POST /api/v1/find-terms`), `check_translation`
  (`POST /api/v1/check-translation`), `suggest_terms` (`GET /api/v1/suggest`), in `text_tools.rs` and
  `text_types.rs`. The tools check the limits: 2,000 characters, at most 50 terms with `total` and a
  `note`, 10 suggestions, a prefix of at least 2 characters. Each error names the field and its limit
  ("text is longer than 2000 characters"). `service.rs` names the tool for each job, and job 2 uses
  `translate_term`. The four old tools do not change.
- **Worker**: three REST reference pages in a new menu group "Texts". A POST page lists the body fields
  of the input schema and shows the request with its JSON body in five languages. Its answers are made
  by `Registry::handle`, and it has no "Try It" link. The endpoint summary, the status table (400 and
  413 for body routes) and the changelog have the new routes. The API reference has 15 pages
  (`tests/pages.rs` 24 pages, `tests/docs_registry.rs` 15). The Worker has no new logic.
- **Scripts**: `e2e_agent.py` runs the three jobs of this ticket through REST and MCP. The MCP SDK and
  python-utcp clients call seven tools; each anonymous MCP run starts in a new minute (30 a minute).
  `cpu-profile.mjs` takes `URL|FILE` for a POST.
- **Docs**: the READMEs, `PAGES.md`, `docs/PRD.md` and `docs/HANDOFF.md`.

### Checks

- `gate.sh`: every line ends with 0. 277 Rust tests, e2e 74/74, agent 95/95 (with the 8 checks of the
  three jobs), accounts 145/145, browser 58/58, both dry runs. Ports 8871/9371/18271/11271.
- `scripts/conformance.sh`: the MCP TypeScript SDK calls 7 tools in the modes auto, legacy, pinned
  2026-07-28, and auto with a key. python-utcp calls 7 tools.
- The test over the whole dictionary (`crates/ink-core/tests/text_tools.rs`): every English and French
  term is found in "We read {term} here.", and every term in the three languages is the first
  suggestion for its full text. "X" is left out because it has 1 character.

### CPU (`scripts/cpu.sh`, local, `wrangler dev`, turns before/after)

The computer ran other tests at the same time, so all numbers are about twice those of ticket 09. A
first search costs 4.5–5.3 ms in ticket 09 and 8.5–18 ms here. Compare the rows with each other, not
with ticket 09. Before is commit 107ea7b; medians in ms.

| Request | Before | After |
| --- | --- | --- |
| First request of an isolate, `GET /api/v1/terms?q=computer` (6 rounds each) | 9.77 | 13.66 (range 9.52–16.21; before 8.51–18.39) |
| Warm `GET /api/v1/terms?q=computer` | 0.93 | 1.29 |
| Warm `GET /api/v1/translate?term=computer` | 2.34 | 2.15 |
| First request, `find_terms` with 2,000 characters (3 rounds) | — | 11.25 (9.66–14.55) |
| First request, `check_translation` with 2 × 2,000 characters (2 rounds) | — | 20.66 (15.99–25.34) |
| First request, `suggest_terms?prefix=zq` (worst prefix, 2 rounds) | — | 13.79 (13.16–14.42) |
| Warm `find_terms`, 2,000 characters | — | 0.77 |
| Warm `check_translation`, 2 × 2,000 characters | — | 1.00 |
| Warm `suggest_terms`: `zq` / `pass` / `co` | — | 1.0–1.85 / 0.99 / 1.32 |

Paired turns, a new isolate each time; the first request is a search or `check_translation`: 4.83 /
9.50, 8.25 / 7.52, 12.33 / 18.46, 11.68 / 20.42 ms. The first `check_translation` of an isolate costs
1.4 to 2 times a first search. When the dictionary is already loaded, the first `find_terms` costs
6.3 ms against 1.7 ms warm. The extra time is the check of the stored term order, the loose list and
the first run of new Wasm code.

The first measurement led to two changes, before the table above. With the old `key_chars` (a chain
of iterator adapters), a first `find_terms` cost 17.8 ms and a first `suggest_terms` 19.3 ms. After
the changes, native: the check of the term order 0.8 → 0.3 ms (this also helps the first
`translate`), a warm `find_terms` 0.63 → 0.23 ms, `suggest` for a rare prefix 0.62 → 0.27 ms; a
search costs about 0.4 ms on the same busy computer. A last change came after the table: a word search
tests the first character first, so `check_translation` is now as fast as `find_terms` natively.

Warm, the three tools cost about as much as a search. The first request of an isolate that is one of
the new tools costs more than a first search, most for `check_translation`.

The times above are local (`wrangler dev`), and they are 3 to 7 times lower than on Cloudflare. Use
them only to compare one request with another on the same computer, not to compare with the 10 ms of
the Free plan. On the preview (`wrangler tail`, `cpuTime`, a new deployment before each pair, commit
430a04f, n=2 each): a first `/api/v1/terms?q=computer` 34 and 35 ms; a first `check_translation` with
2 × 2,000 characters 67 and 36 ms. So a first request is above 10 ms on the preview, for a search too.

Wasm: 1,403,431 → 1,528,082 bytes (522,187 → 566,663 gzip).

### Deviations

- **The page "AI agents" with the three jobs moved to ticket 15** (the guide with its own pages, another
  worker), on the decision of the CTO session. `/api-docs/reference/agents` keeps the list of the tools
  (now seven, from the registry), the addresses and the client setup. The three REST reference pages
  are in this ticket, with real answers. So the last box stays open.
- `find_terms` gives `languages` (a list: `english`, `french`, or both) and not one `language`: 75 keys
  are English and French terms at the same time ("Bus", "C++", "2.0").
- An empty `text`, `source`, `translation` or a prefix under 2 characters is a 400 that names the field,
  as `translate_term` does with an empty term.
- In UTCP, a POST tool takes its JSON body in the argument `body` (`body_field` of the kit). This is the
  rule of the kit, not a gap.

### Release (CTO, 2026-12-23)

Live since 21:16 (Asia/Tokyo) with tickets 15 and 16, version `d0528ecd`, commit `5ce1927`. The last box
is closed by ticket 15: guide pages 5, 6 and 7 show the three jobs, and the reference pages show real
answers. On the preview, a first request of an isolate used 26 to 64 ms of CPU (a search 30 to 46 ms,
`check_translation` with 2 x 2,000 characters 34 and 52 ms), so the new tools are in the range of a
search. Cloudflare stopped none of these requests.
