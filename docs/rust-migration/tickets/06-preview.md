---
type: Ticket
title: "06 — CI, preview and comparison with production"
description: Continuous integration, a workers.dev preview, measurements on a deployed Worker, a real email test and a comparison with production.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["05", "09"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T23:12:43+09:00" }
---

# 06 — CI, preview and comparison with production

Part of [the map](../map.md).

## Scope

- CI: fmt, clippy, tests, audit, deny, `scripts/e2e.sh`, the browser tests (`npm run test:browser`), `wrangler deploy --dry-run`, Wasm size.
- A preview Worker on workers.dev with its own D1 and its own origin setting. The owner approves the deploy and sets the secrets.
- CPU time of each route on the deployed Worker, first and warm request.
- **Real ZeptoMail test:** a code email, a link-only email and a contact message arrive in a real inbox; the code and the link both sign in; a reply to the contact message goes to the sender. No cutover without this.
- A comparison script: all 1,356 entries, about 300 searches (ids, order, totals), each letter and domain, and the 200, 401, 404 and 429 answers of the legacy routes. The production key comes from an environment variable and is never printed. The script sends requests slowly.

## Done when

- [x] The comparison report has no difference, or each difference is listed and accepted by the owner
- [x] The CPU numbers are below 10 ms, or the owner accepted another plan (above 10 ms; the owner accepted it, see "CPU time on Cloudflare")
- [x] The owner confirmed that the emails arrived

## Outcome

The part without Cloudflare is built on `feat/preview`. Nothing was
deployed, no login was made, and no request went to the live site or to a
provider. None of the three boxes is done: each needs the preview on
Cloudflare and the owner.

**Built**

- `wrangler.jsonc`: environments `preview` (workers.dev on, preview URLs
  off, `ROBOTS_NOINDEX`, namespaces 2131–2137) and `production`
  (workers.dev off, no route, `PUBLIC_ORIGIN` of the domain, namespaces
  2031–2037), each with its own D1 placeholder. The top level is the
  local Worker `inkoranyamuga-local` with a fake D1 id. Tested in Rust
  (`tests/schema.rs`) and in Node.js with wrangler's own reader
  (`tests/config/`, 17 tests).
- `X-Robots-Tag: noindex, nofollow` on every Worker answer of the
  preview only (`src/robots.rs`, `src/glue.rs`).
- `scripts/preflight.sh`, `scripts/smoke.sh` (19 requests, 49 checks; runs
  in both modes in `e2e-agent.sh`), `scripts/compare.py` (459 requests to
  each site, 2.5 s apart, resume, accepted differences, OKF report),
  `scripts/cpu-remote.mjs` (`wrangler tail` filtered on its own probe
  header).
- `cargo xtask import-keys` writes a check file; `--revokes` for the
  export after the switch (`e2e-accounts.sh`, 114 checks).
- `Debug` of `PageRequest`, `PageReply` and `Page` shows no query, id or
  body; the unreachable `Page::Contact` and `Page::GetApiKey` are gone.
- CI: fmt, clippy, tests, `cargo audit`, `cargo deny` (`deny.toml`),
  dry-run of both environments, Wasm gzip below 1 MB, `e2e.sh`,
  `e2e-agent.sh`, `e2e-accounts.sh` with a pinned Mailpit, browser tests;
  actions pinned to commits, `contents: read`, time limits.
- `docs/RUNBOOK-CLOUDFLARE.md` (preview) and `docs/RUNBOOK-CUTOVER.md`
  (production, two exports of the keys); ticket 07 follows them.

**Not verified** (needs Cloudflare): `cpuTime` and the header filter of a
live `wrangler tail`; that `wrangler secret put` keeps a `--var` value;
the CPU time of a deployed Worker; the real emails.


### CTO review of the part without Cloudflare

All checks run again: formatting, clippy native and wasm32, audit, deny, documentation, 235 tests, configuration and script tests, the deploy dry-run of both environments, `e2e.sh` 74 of 74, `e2e-agent.sh` 77 and 2 checks, the smoke test in both modes 49 of 49, the MCP and UTCP clients, accounts 114 of 114, browser tests 26 of 26, Next.js lint and types. `actionlint` has one note, on `deploy.yml`, which this ticket does not change and ticket 07 edits. The workflow did not run on GitHub yet.

The rule in the Cloudflare zone is replaced by daily limits in the code (ticket 07, step 3).

### CPU time on Cloudflare (2026-12-22)

The preview is deployed (Workers Free plan, limit 10 ms for one request). `scripts/cpu-remote.mjs`, a new deploy before each first request; `cpuTime` comes in whole milliseconds.

| Route | First request, median of 2 | First, maximum | Warm, median | Warm, maximum |
| --- | --- | --- | --- | --- |
| `/?q=computer` | 29 | 32 | 8 | 29 |
| `/api/internal/terms` | 37 | 64 | 4 | 28 |
| `/api/v1/terms` | 43 | 58 | 4 | 14 |
| `/api/v1/translate` | 47 | 60 | 9 | 16 |
| `/mcp` | 58 | 63 | 5 | 9 |
| `/api-docs/reference/get-term` | 74 | 77 | 2 | 5 |

The target of 10 ms is not reached: the first request of an isolate is far above it, and some warm requests are above it too. All 96 requests got a 200, and no event had the outcome `exceededCpu`. Cloudflare allows an infrequent request over the limit and stops a Worker that is over it often (error 1102).

**Decision of the owner, 2026-12-22:** stay on the Free plan for the release, monitor the CPU time after it (ticket 07), and take the paid plan when more requests go above 10 ms.

### Comparison and emails (CTO session, 2026-12-22)

- **Comparison** with the live site: 459 of 459 requests, 411 equal, 48 with a known
  difference (A1: order inside a group of equal headword and score, 43; A2: a `page` or
  `limit` that is not a number gives the default and no longer a 500, 5), **0 real
  differences**. Report: [06-comparison.md](../reviews/06-comparison.md). The median answer
  is 247 ms on the preview and 337 ms on the live site.
- **The request limit is less exact than before** (A3): see "429" in the report.
- **Emails:** the first test failed. The kit up to 0.3.0 refused a ZeptoMail token that ends
  with `=`, before any request. Corrected in kit 0.3.1; the preview runs a temporary build of
  kit 0.2.0 with only this correction, until ticket 07 step 3 brings 0.3.1. After it, the
  owner tested the emails and confirmed that they work.
- **Accepted by the owner** (2026-12-22): the known differences A1, A2 and A3, with the less exact request limit.
