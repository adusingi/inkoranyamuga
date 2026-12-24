---
type: Ticket
title: "22 — A faster first search"
description: The first search of a new isolate needs 33 to 81 ms of CPU on Cloudflare since the dictionary has 1,624 entries; find where the time goes and make it less.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["21"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T17:34:14+09:00" }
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

- [ ] The parts of a first search with their time, before and after
- [ ] The CPU of a first search on the preview, at least five new isolates for each kind of request, before and after
- [ ] The same answers; the live Worker reads the new seed, or a safe order of the release
- [ ] All checks pass; preview; live after a yes of the owner
