---
type: Ticket
title: "11 — The exact term comes first"
description: A search puts the entries that have exactly the typed term before all similar entries, on the pages, /api/v1 and MCP; the legacy routes keep their order.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["09"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T12:39:30+09:00" }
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

- [ ] Every English, French and headword term of the dictionary, as a search, has at place 1 an
      entry with exactly that term (a test over the whole dictionary)
- [ ] The entries that are not exact keep their relative order (a test)
- [ ] The golden cases and the legacy routes give the same answers as before
- [ ] Tests for: several exact entries, a domain filter, page 2, a query without a trigram, quotes,
      case and white space
- [ ] An end-to-end check for the page, `/api/v1`, MCP and the legacy route with "password"
- [ ] CPU before and after, first and warm request, in the outcome
