---
type: Ticket
title: "03 — Key check, REST /api/v1 and the agent surface"
description: The four tools in one registry, served as REST, OpenAPI, MCP, UTCP, A2A card and llms.txt, with limits per caller.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["02", "kit v0.2.0"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T14:29:17+09:00" }
---

# 03 — Key check, REST /api/v1 and the agent surface

Part of [the map](../map.md).

## Scope

- `crates/ink-tools`: `search_terms`, `get_term`, `list_domains`, `translate_term`, on the kit crate `agent-surface`. No copy of registry or MCP code.
- `GET /api/v1/terms`, `/api/v1/terms/{id}`, `/api/v1/domains`, `/api/v1/translate`; `/api/v1/openapi.json`, `/mcp`, `/utcp`, `/.well-known/agent-card.json`, `/llms.txt`.
- Limits with the kit crate `rate-limit` and Cloudflare bindings (namespace ids that no other Worker of the account uses; 1001 to 1005 are taken): anonymous 30 per minute per client and 20 results; key 120 per minute and 100 results; legacy routes 30 per minute per key; site pages 300 per minute per client, which is also the outer limit before a key lookup.
- Keys with the kit crate `api-tokens`. Legacy 401 and 429 answers keep their exact bodies.
- A `limit` above the maximum of the caller is reduced to the maximum, and the answer says which limit was used.

## Done when

- [x] A drift test proves that every interface lists the same tools and schemas
- [x] The official MCP SDK and python-utcp call all four tools against `wrangler dev`
- [x] Tests for each limit, for a revoked key, an unknown key and a key of another application

## Outcome

### What was built

- `crates/ink-tools`: the four tools on `agent-surface` 0.2.0 (`Tool`
  impls and `REGISTRY`; no copy of kit code). Backend `Glossary` = the
  dictionary (or `None`: 500) and the `Limits` of the caller (20/20
  without a key, 20/100 with one). A larger `limit` is reduced; the
  answer has `limit` (used) and `max_limit`. `translate_term` gives every
  entry with exactly the term; with none, `matches: []` and a `note` that
  names `search_terms`. Texts for agents without Kinyarwanda; the source
  is named plainly (book published by RCHA; "an independent project").
- `crates/ink-worker`: `caller.rs` (levels, key lookup, the kit order:
  outer limit, lookup, caller level; `from_headers` result given to
  `admit` as it is), `surface.rs` (configured origin, caller, dictionary
  only when `Registry::target` names a tool, `handle`), `auth.rs` (legacy
  header rule and bodies), `kit_glue.rs` (wasm32: bindings, D1 lookup,
  request and response). `glue.rs`: the surface paths go to `kit_glue`
  first; `Plan::Key` runs the legacy gate. `routes::Request` lost its two
  header fields; `respond` treats `Plan::Key` as passed.
- `migrations/0002_api_tokens.sql` = `api_tokens::sql::SCHEMA`;
  `wrangler.jsonc`: bindings `RATE_LIMIT_SITE` 300, `RATE_LIMIT_ANONYMOUS`
  30, `RATE_LIMIT_KEY` 120, `RATE_LIMIT_LEGACY` 30, all per 60 s,
  namespace ids 2031 to 2034 (`tests/schema.rs` checks both files).
- `PUBLIC_ORIGIN` Worker variable, no value in `wrangler.jsonc`;
  `npm run dev` and the scripts pass `--var`. Missing or not an origin:
  the surface answers 500 and the log says `PUBLIC_ORIGIN: Missing`.
- Kit dependency: `tag = "v0.2.0"` in the workspace.

### Legacy routes against `api-tokens`

Kept as today (a caller could notice): `bearer` in lower case is no key;
`Bearer  k` keeps the space (invalid); `Bearer ` plus `X-API-Key` is no
key; `Bearer a` wins over `X-API-Key: b` (no "two keys" refusal); an
empty `X-API-Key` is no key; the bodies of 401 and 429. Different by
design: the outer limit (300) comes before the key check, also for a
request without a key; the 30 a minute is a fixed minute per location,
not a sliding window in one server; the 429 also has `Retry-After: 60`;
a failed lookup is a JSON 500; "last used" and the request count are not
written (ticket 05 can add `sql::touch`). Old keys of the Next.js app
have the `api-tokens` shape (`ink_live_` + 32 base64url).

### Checks (local, Apple M5, wrangler 4.176.2)

- `cargo fmt --check`; clippy `--workspace --all-targets` and wasm32
  (`ink-worker`, `ink-tools`) with `-D warnings`; `cargo test
  --workspace`: 100 passed, 0 failed; `cargo doc` `-D warnings`;
  `cargo audit`: only the allowed `chrono` warning.
- `pnpm lint` (now ignores `target/**`: `cargo doc` wrote JavaScript
  there and gave 20 warnings), `npx tsc --noEmit`: pass.
- `E2E_PORT=8791 INSPECTOR_PORT=9231 bash scripts/e2e.sh`: 74 of 74;
  `scripts/e2e-agent.sh`: 39 of 39 (every limit at N+1 on the local
  bindings, revoked, unknown, foreign and malformed keys, `Bearer`,
  `bearer`, `BeArEr`, `X-API-Key`, legacy bodies, origin, 413, one
  content type); `scripts/conformance.sh`: the MCP TypeScript client
  2.6.0 (auto, legacy, pinned 2026-07-28, with a key) and python-utcp
  1.2.0 call all four tools. Worker logs: no key, address or query.
- Two mutations: the key limits (killed); a malformed key refused before
  the outer count survived at first, so a test was added (now killed).
- The conformance run found one bug, fixed: the surface sent two
  content types (`from_bytes` default plus the crate's).

### Measurements (method and tables in `crates/ink-worker/README.md`)

Wasm 1,081,006 B raw, 366,173 B gzip (ticket 09: 519,007 / 195,328).
First request of an isolate, internal route, 10 rounds: 5.06–6.26 ms,
median 5.35 (ticket 09: median 4.71). First `/api/v1/terms` request, 5
rounds: 7.15–8.52 ms, median 7.80. First `translate`: 2.05–2.24 ms.
`/api/v1/openapi.json`: 2.84–3.10 ms. Start-up 4.8–6.7 ms (one 15.2).

### After the merge with ticket 04 (CTO review)

- One merge of `development`. The agent paths reach the surface for
  every method, never a page (`tests/routing.rs`, and 36 e2e checks:
  six paths, six methods). The pages have the site limit of 300 a minute
  per client before the dictionary load; over it a page is the HTML 429
  page (security headers, `no-store`, `Retry-After`), `/results` too;
  static files do not count.
- One source: `facts.rs` reads the levels, `Limits` and the page sizes;
  the endpoint pages take paths, parameters and descriptions from the
  registry, and every `/api/v1` example answer comes from
  `Registry::handle` (`pages/answers.rs`). The legacy 429 body comes from
  `auth.rs`. `tests/docs_registry.rs` fails on a path or parameter that
  the registry does not have; `tests/limit_texts.rs` fails when the
  texts for agents (30, 20, 120, 100) or the schema maximum differ from
  `caller.rs` and `Limits`.
- Statements of the API pages that were wrong: `{entry_id}` (it is
  `{id}`); the list answer `data` (it is `results` and `max_limit`); the
  translate and domains answers as arrays (they are `{term, matches,
  note}` and `{domains}`); `q` "required"; "list endpoints take page and
  limit"; a 401 for a missing key; 404 on every endpoint; 400, 405, 413
  and 503 missing; `X-API-Key` "legacy routes only"; nothing on `bearer`
  in any case, the site limit, `Retry-After`, the envelope, or the key in
  the MCP client configuration.
- `tests/surface.rs` is split into limits, keys and tools.
- Checks: fmt; clippy native and wasm32; 150 tests; `cargo doc`;
  audit (only the allowed `chrono` warning); `pnpm lint` (two warnings
  of ticket 04's scripts fixed) and `tsc`; `e2e.sh` 74/74;
  `e2e-agent.sh` 77 + 2 + 1; MCP and UTCP conformance; browser tests
  17/17; screenshots of six API pages at 1440 and 390 px, no overflow.
- CPU (6 new isolates each, first `/api/v1/terms`): after the merge
  median 8.0 ms (7.67–12.04), Wasm 1,332,194 B. `opt-level "s"`: 8.25,
  not kept. `wasm-opt -Oz`: 7.77 (7.52–9.50), Wasm 1,124,474 B (410,602
  gzip), kept. `-Oz` with `opt-level "z"` for the kit and serde crates:
  7.73, not kept. `cpu.sh 10`: first request API 4.81–5.35 ms, page
  5.40–5.68 ms. An API reference page as the first request: 6.93–7.33
  ms. **The target of 6.5 ms is not reached.** The time: dictionary load
  about 2.3 ms; the first use of the surface code 2.5 ms more than its
  second use (warm: 0.66 ms), most likely lazy compilation of Wasm
  functions (not proven); no schema or regular expression on a call
  path. A kit change is not shown to help, so none is proposed.
- The pages take their origin from the request URL (ticket 04), the
  surface from `PUBLIC_ORIGIN`.

### Not verified, and choices for the CTO

- **CPU:** the first request on the agent surface is 7.5–9.5 ms
  locally (median 7.77), below the 10 ms limit but not with much margin.
  Not tried: caching the documents, or moving the term order of
  `translate` (1.7 ms at its first call) into the load.
- A deployed Worker, real rate-limit bindings on Cloudflare, and a key
  lookup on remote D1 are not tested.
- `OnFailure`: outer allows, the other levels refuse (as in the kit
  example). The outer level is the site level that ticket 04 can use with
  `check_client(caller::SITE)`.
- Documents (`/llms.txt`, OpenAPI, …) count at the anonymous level.
- No usage report (step 7 of the kit README) and no Analytics binding.
- The namespace ids 2031 to 2034 are free in this repository; the other
  Workers of the account were not checked.
- `utcp-http` 1.1.15 was not checked against a newer release.

### CTO review

All checks run again with the kit at its tag `v0.2.0`: formatting, clippy native and wasm32, audit, documentation, 150 tests, `scripts/e2e.sh` 74 of 74, `scripts/e2e-agent.sh` 77 and 2 checks, the official MCP and UTCP clients, browser tests 17 of 17, Next.js lint and types. Own screenshots of ten API pages at three widths: no overflow, no console error.

CPU of the first request of a new isolate (local): 4.81 to 5.15 ms on the internal API, 5.41 to 5.54 ms on a page, 7.36 to 8.91 ms on `/api/v1/terms` (five rounds, median 7.80). The target of 6.5 ms for `/api/v1` is not reached. Accepted for now, because it is below the limit of 10 ms and more local changes would be guesses. Ticket 06 measures a deployed Worker, and that result decides.

Accepted choices: the outer limit lets requests pass when its counter fails, the other levels refuse; the documents for agents count at the anonymous level; no usage report; namespace ids 2031 to 2034.
