---
type: Ticket
title: "22 — A faster first search"
description: The first search of a new isolate needs 33 to 81 ms of CPU on Cloudflare since the dictionary has 1,624 entries; find where the time goes and make it less.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["21"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T21:22:04+09:00" }
---

# 22 — A faster first search

Since ticket 18 the first requests of an isolate with a search use 33 to 81 ms of CPU on the preview (30 to 46 ms
before, in fewer measurements). The limit of the Free plan is 10 ms; Cloudflare stopped no request so far (0 errors
in 6,328 requests until 2026-12-24). Ticket 09 made the first load faster and has the method and its numbers.

## What to do

1. Measure first: which part of a first search takes the time (decode, tables of the stored index, trigram sets of the
   synonyms, the search, the page). `scripts/cpu.sh`, `scripts/cpu-profile.mjs`, `scripts/cpu-remote.mjs`.
2. Change only what the numbers show. Work that the seed can do belongs in the seed.
3. The answers stay the same: every search of the tests of tickets 01, 11 and 18 gives the same order and scores.

## Done when

- [x] The parts of a first search with their time, before and after
- [x] The CPU of a first search on the preview, at least five new isolates for each kind of request, before and after
- [x] The same answers; the live Worker reads the new seed, or a safe order of the release
- [x] All checks pass; preview; live after a yes of the owner (2026-12-24 21:15, version 515d50af)

## Outcome

Branch `perf/first-search`. The numbers of Cloudflare are in "On the preview". All other numbers are local: Apple M5 laptop, `wrangler dev` (workerd), a new isolate for each first request.
Cloudflare is about 5 times slower, so look at the shares, not at the milliseconds.

### Where the time of a first search went (before)

V8 profiler, a build without `wasm-opt` and with the function names, 6 new isolates, median. First request
`/api/v1/terms?q=computer`, 8.3 ms in total:

| Part | Time |
| --- | --- |
| D1 client and the D1 answer | 0.46–0.55 ms |
| Copy of the pieces (`TextEncoder`) and the UTF-8 check | 0.6–0.75 ms |
| Read of the stored index | 1.0–1.2 ms (base64 trigram sets: 0.33–0.39) |
| Tables of the index (`from_parts`) | 0.08 ms |
| Trigram sets of the synonyms (first search) | 0.46 ms |
| Search: a merge of the query with every set (about 190,000 steps) | 1.39–1.56 ms |
| The rest of the request (surface of the kit, JSON) | 2.5–2.7 ms (own code about 1.05) |
| V8 `(program)` and GC | 0.9 ms |

The start of the Wasm is not inside a request (`wrangler check startup` gave 3.8 ms once; not measured
again, and this change does not touch it). So the search
itself (synonym sets and the merge, 1.9–2.0 ms) was the largest part that this repository can change, then the
read of the sets.

### What changed

Stored form 3 (`ink-index/3|`): an inverted index, trigram to fields, made by the seed
(`crates/ink-core/src/stored/postings.rs`). It has the synonym sets too, so the first search makes none. A search
reads only the fields of its query trigrams (about 2,700 for "computer") and counts them. The text is 735,061 bytes
(form 2: 913,608). The fields use gaps of a fixed width: varint gaps were 30 % shorter but 0.85 ms to read instead
of 0.50 ms in cold Wasm. `loose_terms` now computes the key before the rank (0.1 ms less for suggest and check).

| Part, first `/api/v1/terms?q=computer` | Before | After |
| --- | --- | --- |
| Read of the stored index | 1.0–1.2 ms | 1.10 ms (postings 0.58) |
| Synonym sets | 0.46 ms | 0 |
| Search | 1.39–1.56 ms | 0.39 ms |
| Whole request (profiling build) | 8.32 ms | 7.05 ms (−15 %) |

### First request of a new isolate, release builds

10 new isolates for each kind, the old and the new Worker in turn, median (lowest–highest); then the same request
warm.

| Request | Before | After | Change | Warm before → after |
| --- | --- | --- | --- | --- |
| `/api/v1/terms?q=computer` | 9.63 (9.13–14.85) ms | 8.35 (7.93–14.93) ms | −13 % | 0.94 → 0.47 ms |
| `/api/v1/terms?q=imbonwa` | 9.91 ms | 8.38 ms | −15 % | 0.86 → 0.55 ms |
| `/?q=amakuru` | 7.03 ms | 5.77 ms | −18 % | 0.91 → 0.47 ms |
| `/` | 5.31 ms | 5.30 ms | 0 % | |
| `/entry/rcha-it-000286` | 4.84 ms | 4.72 ms | −2 % | |
| `/api/v1/suggest?prefix=pass` | 10.99 ms | 11.00 ms | 0 % | |
| `POST /api/v1/check-translation` | 10.37 ms | 10.30 ms | −1 % | |

### On the preview (CTO, 2026-12-24, 19:50 to 20:23)

The old (16eb38a) and the new Worker in turn on the same D1, 12 deploys each, `scripts/cpu-remote.mjs`; each first
request came from a new isolate. Cloudflare gives whole milliseconds.

| Request | Before: median (lowest–highest) | After | Count |
| --- | --- | --- | --- |
| First `/api/v1/terms?q=computer` | 59.5 (28–84) ms | 53 (27–57) ms | 6 + 6 |
| First `/?q=computer` | 49 (33–96) ms | 39.5 (35–65) ms | 6 + 6 |
| Both kinds of first request | 57 ms, mean 58.2 | 45.5 ms, mean 45.4 | 12 + 12 |
| Warm `/api/internal/terms?q=computer` | 3 ms | 1 ms | 12 + 12 |

The numbers of a first request vary a lot: with 12 against 12, a random order gives such a gain in 5 % of the cases.
The direction agrees with the local numbers, which vary less. The gain of the warm search is clear. No request was
stopped. A first request still needs four to five times the 10 ms of the Free plan; the rest is outside the search.

### Tried and refused

- Varint gaps in the postings: shorter, but slower to read (above).
- Read the postings only at the first search: the reader must refuse a damaged text at the load (ticket 09).
- Keep the ASCII areas out of the UTF-8 check: about 2 %, below the 5 % rule.
- Drop the check of the term order at the first `translate`: a decision of ticket 09.
- The loose list of suggest and check in the seed: about 9 % for those two, not for a search, and a change of
  the rules of `loose_key` would then need a new seed. A candidate for its own ticket.
- The page (askama) and the surface of the kit: not in this ticket (the kit does not change).

After this change no part of a first search that this repository owns is above about 5 % of the request.

### Same answers

- Every test of the order and scores (golden, old headwords, exact first) passes unchanged.
- All 6,360 query texts (each headword, synonym, English and French term) on both orders, without a filter, with a
  domain and with a letter, and the last pages: 62,728 lines, the old (16eb38a) and the new code bit for bit equal.
- The form 2 text of the new seed is byte for byte the text of before (version 377b56a224f92614).

### Release order

`docs/RUNBOOK-CLOUDFLARE.md`, "Stored form 3": live-reads-seed → migrate (0007, one new table) → seed → preflight
→ deploy → smoke. The seed writes form 2 with the statements of before and form 3 with its own row in
`dictionary_forms`; the delete keeps the pieces of both. So the live Worker reads the same rows between the seed
and the deploy, and a rollback reads form 2. Seed: 1,668 statements, longest 89,995 bytes (limit 100,000), 9 + 11
pieces. Proof: `scripts/live-reads-seed.sh origin/main` passes (1,624 entries), `scripts/preflight_test.sh` has a
case for a D1 without the row of form 3, and `scripts/e2e.sh` passes.

### Review by the CTO

One fault, corrected with this ticket: `scripts/live-reads-seed.sh` always tested form 2, so after this release it
would refuse every later seed (the live Worker then reads form 3). It now takes the form that the Worker of the ref
asks D1 for; tested with `origin/main` (form 2) and with this branch (form 3). The old Worker answered on the
preview from the new seed.

### Checks

The gate (`gate.sh`, ports of this worker): every line ends with 0. `cargo test --workspace`, clippy (host and
wasm32), the e2e test (74 of 74) and the preflight tests pass. 340 tests pass, 0 fail. Wasm: 2,000,686 bytes (before: 1,997,847).

### Not sure

- The first request of suggest and check stays at about 11 ms locally; most of it is the surface of the kit and
  the loose list.
