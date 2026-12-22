---
type: Ticket
title: "09 — A cheaper first request"
description: Read the stored dictionary in place, so that the first request of a new isolate stays well below the 10 ms CPU limit of the free plan.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["02"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T10:56:49+09:00" }
---

# 09 — A cheaper first request

Part of [the map](../map.md).

The first request of a new isolate used 7.9 to 10.9 ms of CPU in five local rounds of the CTO review (ticket 02 measured 7.6 to 9.3 ms). The free plan allows 10 ms, and a Cloudflare machine is slower than the test computer. Most of the time goes to about 13,000 small strings that the reader allocates.

## Scope

- Profile the first request first: D1 answer, copy to Wasm, parse, index, search.
- A stored form that the reader uses in place: one text that the index owns, with positions, and no allocation for each term or entry. The headword order and the first letters are stored too, if the profile shows that they matter.
- Entries are read through a borrowed view with the field names of today, so that the routes and the pages keep their shape.
- The rules of ticket 02 stay: a cut, mixed or damaged text is refused, never read wrongly; D1 keeps the data; the seed is idempotent and safe when it stops halfway.

## Done when

- [ ] All golden cases and recorded answers pass on the new form
- [ ] Ten rounds of `scripts/cpu.sh`: the median of the first request is at most 5 ms and no round is above 7 ms, or the outcome shows with a profile why this is not possible
- [ ] Damaged input gives an error and never a panic
