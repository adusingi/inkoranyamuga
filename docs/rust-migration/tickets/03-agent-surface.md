---
type: Ticket
title: "03 — Key check, REST /api/v1 and the agent surface"
description: The four tools in one registry, served as REST, OpenAPI, MCP, UTCP, A2A card and llms.txt, with limits per caller.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["02", "kit v0.2.0"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T13:35:08+09:00" }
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
- Kit dependency: `rev = "651c325b…"` (0.2.0) in the workspace. CI can
  build only after the kit is pushed; then `rev` becomes
  `tag = "v0.2.0"`.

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

### Not verified, and choices for the CTO

- **CPU:** the first request on the agent surface is near the 10 ms
  limit locally, and the median of the internal first request is now
  above the 5 ms goal of ticket 09. The kit crates double the Wasm. Not
  tried: `opt-level = "s"`, `wasm-opt`, or caching the documents.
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

