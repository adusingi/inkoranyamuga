---
type: Ticket
title: "02 — Worker, D1 schema and seed"
description: The Worker loads the dictionary from D1 and answers the internal routes and the bodies of the legacy routes.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["01"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T10:17:26+09:00" }
---

# 02 — Worker, D1 schema and seed

Part of [the map](../map.md).

## Scope

- `crates/ink-worker` (workers-rs), started from `examples/worker-starter` of the kit; `wrangler.jsonc`, D1 migrations. Logic is tested natively; only a thin glue file is wasm32-only.
- D1: tables `domains` and `entries` (same ids as production), and the dictionary as a few JSON chunks with a version. D1 refuses one SQL statement above 100 KB, so chunks are smaller than that; check the current limits in the Cloudflare documentation.
- A Rust `xtask seed` writes the SQL from `data/dictionary.json`. It is idempotent: a second run changes nothing.
- The Worker loads the chunks once per isolate. A failed load is not cached. Measure the first request and a warm request against the 10 ms CPU limit of the free plan.
- `GET /api/internal/terms` and `/api/internal/domains`: same JSON as today, field order included.
- The bodies of `GET /api/terms`, `/api/terms/{id}`, `/api/domains`. The key check comes in ticket 03; until then these routes answer 401.
- `translate` in `ink-core` treats the quote characters (`'`, `’` and the other forms of `normalizeQuotes`) as equal, and a run of white space as one space. 172 English and French terms have a quote, in two forms, so an exact match would miss them.
- One change to today's behaviour: a `page` or `limit` that is not a number gives the default. Today it gives error 500.

## Done when

- [ ] Tests compare each route with recorded production answers
- [ ] `wrangler dev` with a fresh local D1 answers all routes; the commands are in the RUNBOOK
- [ ] The CPU and size measurements are in the outcome, with the method
