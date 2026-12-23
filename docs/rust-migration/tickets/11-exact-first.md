---
type: Ticket
title: "11 — The exact term comes first"
description: A search puts the entries that have exactly the typed term before all similar entries, on the pages, /api/v1 and MCP; the legacy routes keep their order.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["09"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T14:14:40+09:00" }
---

# 11 — The exact term comes first

Part of [the map](../map.md). The owner agreed on 2026-12-23.

## Why

A visitor who types "password" sees "Ijambo banga" (Password) at place 7, after "Paki"
(Package). The order comes from `pg_trgm` of the old app: the score compares the typed text with
all terms of an entry together, so an entry with many terms gets a low score.

Each different term of the dictionary as a search, without a filter (2026-12-23, lower case). The
place is that of the first entry that has the term:

| Terms | Searches | Place 1 | Place 2 to 5 | Place 6 to 20 | Later |
| --- | --- | --- | --- | --- | --- |
| English | 1,889 | 1,535 | 260 | 76 | 18 |
| French | 1,643 | 1,439 | 146 | 48 | 10 |
| Kinyarwanda headword | 1,322 | 1,321 | 1 | 0 | 0 |

Examples: "software" 35, "data" 45, "logiciel" 40, "mot de passe" 7.

## Scope

- **Rule.** Entries that have the typed text as an exact headword, Kinyarwanda synonym, English
  term or French term come first. All other entries follow in the order of today. In both groups
  the order is the score, then the headword order.
- **Exact** has the meaning of `translate`: case, white space around the text, a run of white space
  and the form of a quote do not count. One definition in the code, not a second one.
- An exact entry is always a result, also when its similarity is at or below 0.05 or the query has
  no trigram. The domain filter still applies. Pages and `total` are correct, and no entry comes
  two times.
- **Where.** The pages (`/` and `/results`), `/api/v1/terms` and the tool `search_terms` (MCP,
  UTCP).
- **Not where.** `/api/terms*` keeps its order, scores and totals (decision D8). The caller chooses
  the order with a named option; it is never a hidden default. The golden files of PostgreSQL do
  not change.
- `score` keeps its meaning (similarity), so the first result can have a lower score than the
  second. The description of the tool, of the field, `llms.txt`, OpenAPI and the API pages say so
  in simple English, from the registry.
- No change of the stored form, the dictionary, D1 or the look of the pages.
- **CPU.** The site is on the Workers Free plan. The first request of an isolate must not become
  measurably slower.

## Done when

- [x] Every English, French and headword term of the dictionary, as a search, has at place 1 an
      entry with exactly that term (a test over the whole dictionary)
- [x] The entries that are not exact keep their relative order (a test)
- [x] The golden cases and the legacy routes give the same answers as before
- [x] Tests for: several exact entries, a domain filter, page 2, a query without a trigram, quotes,
      case and white space
- [x] An end-to-end check for the page, `/api/v1`, MCP and the legacy route with "password"
- [x] CPU before and after, first and warm request, in the outcome

## Outcome

**Live since 2026-12-23, 14:12 (Asia/Tokyo)**, version `d4cbbc1d`. The smoke test (49 checks) and the
check of the correction page pass on the live site. For a short time after the deploy, a few answers still
had the old order: Cloudflare answers with the old version until all its places have the new one. So
check a new behaviour again some minutes after a deploy.

**What was built.**

- `ink_core::Order` with two values, and a field `order` in `SearchOptions`.
  `SearchOptions` has no `Default` any more: a caller writes
  `SearchOptions::new(Order::Similarity)` or `SearchOptions::new(Order::ExactFirst)`,
  so the order is never a hidden default (a `bool` or a default value could
  be forgotten; a missing field does not compile).
- `Order::Similarity`: the order of PostgreSQL. `/api/terms*`,
  `/api/internal/terms` (`params.rs`), the example body of the legacy API
  pages and the golden tests use it.
- `Order::ExactFirst`: the pages `/` and `/results` (`pages/view.rs`) and the
  tool `search_terms` (`/api/v1/terms`, MCP, UTCP). The exact entries come
  first, then all others in the order of today; in both groups by score,
  then headword. An exact entry is a result also when its similarity is at
  or below 0.05, or when the query has no trigram (its score is then 0).
- One definition of "exact": `has_key` in `translate.rs` (the key of
  `translate`); `translate` uses it too.
- CPU: no term order, no key for each term. The search loop now counts the
  shared trigrams of each field (`shared_of`, then `ratio`; the same float
  computation as before). Only a field that has every trigram of the query
  is compared with the key (`exact.rs`). The 33 synonyms have no trigram
  set, so each is compared. A query without a trigram makes every field a
  candidate. A unit test (`equal_keys_give_the_same_trigrams`) proves for
  every character of the dictionary against all of Unicode that two texts
  with the same key have the same trigrams, so the filter misses no exact
  entry.
- Texts: the tool description (and so `llms.txt`, OpenAPI, MCP, UTCP and
  the API pages), the field docs of `q`, `score` and `results`, the page
  "Search Terms", `ink-tools/README.md`, `ink-core/README.md`, `PAGES.md`,
  `PRD.md`. `score` is now "from 0 to 1" (an exact entry can have 0).

**Place 1 after the change** (same method as the table above: each
different term in lower case, without a filter; the place of the first
entry with that term in the same field, written the same way):

| Terms | Searches | Place 1 | Place 2 to 5 | Later |
| --- | --- | --- | --- | --- |
| English | 1,889 | 1,888 | 1 | 0 |
| French | 1,643 | 1,640 | 3 | 0 |
| Kinyarwanda headword | 1,322 | 1,321 | 1 | 0 |
| Synonym (before: 5 at place 1, 5 not found) | 33 | 33 | 0 | 0 |

The 5 that are not at place 1 by this strict method have an exact entry at
place 1 by the rule of the ticket: the same text in another field, or in
another quote form ("fond d'écran" and "fond d’écran", "umutekano
w'amakuru"). The test `every_term_of_the_dictionary_is_at_place_one`
checks all 4,757 different terms by the rule of the ticket: 0 missed. "password" now
has "Ijambo banga" at place 1 (before: place 7).

**Tests.** `crates/ink-core/tests/exact_first.rs` (8 tests, all failed
before the change): "password", the whole dictionary, the order of the
other entries (7 queries, every page, no duplicate, `total`), three exact
entries and page 2, the domain filter, case, white space and quotes, a
query without a trigram, an exact entry below 0.05. Unit tests in
`exact.rs`; one test each in `ink-tools` and `pages/view.rs`.
`tests/damaged.rs` now runs both orders. `e2e_agent.py` checks "password"
on `/results`, `/api/v1/terms`, MCP `search_terms` and `/api/terms`
(place 7 kept); it uses a new test key `active9`. The golden tests, the 33
recorded answers and `e2e.sh` (74 checks) are unchanged and pass. Gate:
every line 0, 249 tests.

**CPU** (`scripts/cpu.sh`, Apple laptop, local `wrangler dev`, base commit
91d34d0 and this branch, in turns; ms, range and median):

| Request | Before | After |
| --- | --- | --- |
| First of an isolate, `/api/internal/terms?q=computer` (10 rounds each) | 5.41–6.66, median 6.04 | 5.35–7.44, median 5.99 |
| First of an isolate, `/?q=computer` (10 rounds each) | 5.38–7.21, median 5.82 | 5.53–6.80, median 6.02 |
| First of an isolate, `/?q=password` (20 rounds each) | 5.07–9.92, median 5.41 | 5.46–10.40, median 5.75 |
| Same, 3 more pairs of 10 rounds, medians | 5.54, 5.48, 5.48 | 5.68, 5.58, 5.64 |
| Warm `/api/internal/terms?q=computer` | median 0.82 | median 0.85 |
| Warm `q=ikoranabuhanga&limit=100` | median 0.92 | median 0.87 |
| Warm `/results?q=password` | median 0.59 | median 0.59 |
| Warm `/api/v1/terms?q=computer` | median 0.73 | median 0.79 |
| First `/api/v1/terms?q=password` after a page | median 3.56 | median 3.60 |

The first page request may be about 0.1 ms slower (one or two samples of
78 µs); this is at the limit of the method. Two controls: with the page
set to `Order::Similarity` (no exact test runs), the pairs were 5.38 →
5.61 and 5.58 → 5.54; with the exact test kept out of the loop function
(`#[inline(never)]`), 5.51 → 5.81, 5.81 → 5.65 and 5.58 → 5.71. So the
pairs go both ways, and the synonym comparisons are not the cause (without
them: 5.57 → 5.68, 5.51 → 5.71). Natively the exact order adds 0.005–0.015 ms
to one search (`examples/bench.rs`, which now times both orders). The
Wasm grew by 3,512 B (1,424,328 B, 526,881 B gzip -9).

**Deviations.**

- `SearchOptions` lost `Default`; every caller now names the order.
- A synonym counts only as a whole string. Most synonyms hold several words
  with their pronunciation ("Incapisho (incapiisho); buto yo gusohora
  …"), so a visitor rarely types one exactly. Splitting them is a change
  of the data rules, not of this ticket.
- `/api/internal/terms` keeps the legacy order, like `/api/terms`: it gives
  the body of the old app.
- The README of the Worker keeps its measurement section; the numbers of
  this ticket are here only.

