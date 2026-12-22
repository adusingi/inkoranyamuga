---
type: Ticket
title: "02 — Worker, D1 schema and seed"
description: The Worker loads the dictionary from D1 and answers the internal routes and the bodies of the legacy routes.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["01"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T10:56:49+09:00" }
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

- [x] Tests compare each route with recorded production answers
- [x] `wrangler dev` with a fresh local D1 answers all routes; the commands are in the RUNBOOK
- [x] The CPU and size measurements are in the outcome, with the method

## Outcome

- `translate` (own commit): case, surrounding space, runs of white space
  and the quote forms `'` `‘` `’` `‚` `‛` `` ` `` `´` are equal. Deviation:
  171 English and French terms have a quote, not 172.
- `ink-core` stored form: `Index::to_stored_json` / `from_stored_json`,
  normalized entries as JSON arrays plus the precomputed trigram sets
  (4 base64 characters per 24-bit trigram), 753,801 B. The golden test runs
  all 603 PostgreSQL cases on an index read from it too. The `translate`
  list is built at the first `translate` call. Reason: measured first;
  the trigram extraction was 2.4–2.9 ms of a 4.1–7.0 ms cold load as Wasm.
- `cargo xtask seed` writes `target/seed/dictionary.sql` (not committed):
  upserts that write only a changed row, 9 pieces of at most 89,995 bytes
  per statement (D1 limit 100,000 B, checked on 2026-12-22 in the D1
  limits page), the pointer row last, old pieces deleted after it.
- `crates/ink-worker`: routes as native functions, `src/glue.rs` the only
  wasm32 file. `wrangler.jsonc` without an account id; wrangler 4.176.2
  pinned in the crate folder; port 8791.
- Recorded answers: 35 requests to the live site (36 with one header
  check). 33 compare by status and body text, rows with an equal headword
  and score as a set; 28 of them are equal byte for byte. `page=abc` and
  `limit=` gave 500; now the default. The key routes were not recorded
  (no key): their bodies come from the TypeScript code (same `search()`,
  same domain query, the search row without `score` for `/api/terms/{id}`,
  the bodies of `requireApiKey`).
- Checks: `cargo fmt --check`; clippy native and wasm32 with `-D warnings`;
  `cargo test --workspace` (57 results, 0 failed); `cargo xtask seed`;
  `bash crates/ink-worker/scripts/e2e.sh` 74 of 74; `pnpm lint`,
  `npx tsc --noEmit`, `pnpm build` pass (ESLint now skips the generated
  Worker build folders).
- Isolates: only a finished index is kept; each request does its own D1
  I/O (Workers forbid I/O for another request). An isolate keeps an old
  data version until it ends; a deploy after the seed starts new ones.

### Measurements (method in `crates/ink-worker/README.md`)

Local only, Apple M5, workerd 1.20261217.1. A Cloudflare machine is
slower; these numbers cannot prove the 10 ms limit. Not measured: a
deployed Worker.

| What | Result |
| --- | --- |
| CPU, first request of an isolate (V8 profiler of `wrangler dev`, 6 isolates) | 7.6–9.3 ms |
| CPU, warm search / 100-row search / browse / domains | 0.8–0.9 / 1.0–1.2 / 0.2 / 0.1 ms |
| CPU, start-up (`wrangler check startup`) | 4.9 ms |
| Wasm | 564,639 B raw, 210,925 B gzip -9; upload 588.83 KiB, gzip 220.00 KiB |

The first request is near the limit. A format without JSON would save
about 0.5 ms (measured), so it stays JSON. For the CTO: measure `cpuTime`
on the preview (ticket 06); if it is over 10 ms, the options are the paid
plan or a smaller first load (for example the definitions in a second
step).

### CTO review

All checks run again: formatting, clippy native and wasm32, audit, 57 tests, end-to-end 74 of 74, Next.js lint, types and build. Five rounds of `scripts/cpu.sh`: first request 7.87, 7.99, 8.12, 8.45 and 10.95 ms. This is too near the limit, so [ticket 09](09-first-load.md) makes the first request cheaper now and does not wait for the preview.
