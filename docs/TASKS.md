---
type: TaskList
title: TASKS — Inkoranyamuga Online Dictionary
description: Done work in short and the open follow-ups of Inkoranyamuga on the Rust Worker.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T09:57:56+09:00" }
---

# TASKS — Inkoranyamuga Online Dictionary

## Open

- [ ] CPU time of the first seven days after the cutover (from
  2026-12-23): each day, the requests, the median and the 99th percentile
  of the CPU time, and the requests that Cloudflare stopped. A stopped
  request of a visitor: ask the owner for the paid plan
  ([ticket 07](rust-migration/tickets/07-cutover.md), step 7).
- [ ] The content security policy refuses the visitor statistics script
  that Cloudflare adds to the pages. Decide: permit it in the policy, or
  turn the statistics off in the zone (ticket 07, outcome of steps 4
  and 5).

## Done

- [x] **V1, the old app**: search, entry pages, about,
  contact form, REST API with keys, themes. Code under the tag
  `nextjs-final`.
- [x] **Public repository** with a fresh history (Apache-2.0 for the
  code); the dictionary entries as `data/dictionary.json`, the RCHA name
  corrected, and a plain statement that the project is not affiliated
  with RCHA.
- [x] **Rust on Cloudflare Workers** (2026-12-22 to 2026-12-23), in nine
  tickets: the search core, the Worker and D1, the agent surface, the
  pages, sign-in by email with keys and contact, the preview, the cutover
  by Worker route, a cheaper first request, and the removal of the old
  stack. Map and tickets: [docs/rust-migration](rust-migration/index.md).
