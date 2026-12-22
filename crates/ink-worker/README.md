---
type: Readme
title: ink-worker
description: The Cloudflare Worker of Inkoranyamuga in Rust; it loads the dictionary from D1 once per isolate, answers the dictionary routes of the Next.js app with the same JSON behind the same key rules, draws the web pages, and serves the agent surface (REST /api/v1, MCP, UTCP, A2A card, llms.txt) with rate limits and API keys; with its tests and its CPU and size measurements.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T13:35:08+09:00" }
---

# ink-worker

The Worker reads the stored search index (`ink_core::Index::to_stored`)
from D1 at the first request of an isolate, keeps it in memory, and
answers:

| Route | Answer |
| --- | --- |
| `GET /api/internal/terms`, `/api/internal/domains` | The JSON of the Next.js routes, field order and number format included. |
| `GET /api/terms`, `/api/terms/{id}`, `/api/domains` | The same JSON behind the key gate of `requireApiKey`: its header rules and its 401 and 429 bodies, 30 requests a minute for each key. |
| `/api/v1/…`, `/api/v1/openapi.json`, `/mcp`, `/utcp`, `/.well-known/agent-card.json`, `/llms.txt` | The agent surface of `crates/ink-tools` (kit crate `agent-surface`): 30 requests a minute and 20 results without a key, 120 and 100 with one. Every method of these paths goes there. |
| `GET /`, `/results`, `/entry/{id}`, `/about`, `/contact`, `/get-api-key`, `/api-docs/…`, `/sitemap.xml`, `/robots.txt` | The web pages, drawn with askama, 300 requests a minute for each client; see [PAGES.md](PAGES.md). |
| Other paths under `/api`; methods other than GET and HEAD | 404 or 405, `{"error": …}`. Other paths outside `/api` get the 404 page. |

One change to today: a `page` or `limit` that is not a number gives the
default (today: error 500). A failed load gives the generic 500 body of the
route (`{"error":"Search failed"}` and so on); the log names the step, never
SQL or data.

## Files

| File | What it does |
| --- | --- |
| `src/routes.rs` | The routes as plain functions: request in, status and body out. |
| `src/params.rs`, `src/body.rs` | Query string (`URLSearchParams`, `parseInt`), JSON bodies. |
| `src/auth.rs` | The header rule and the 401, 429 bodies of the legacy key gate, with the differences to `api-tokens`. |
| `src/caller.rs` | The rate-limit levels and the key lookup (kit crates `rate-limit`, `api-tokens`), for the agent surface and the legacy routes. |
| `src/surface.rs` | The agent surface: configured origin, caller, dictionary only for a tool call, `Registry::handle`. |
| `src/chunks.rs` | The D1 query and the check of the pieces. |
| `src/cache.rs` | The index of one isolate. |
| `src/glue.rs` | wasm32: `fetch` event, D1 (each piece copied with `TextEncoder`), response. |
| `src/kit_glue.rs` | wasm32: the rate-limit bindings, the key lookup in D1, the request and response of the agent surface. |
| `src/pages/`, `templates/`, `public/` | The web pages: routes and views, askama templates, CSS, JavaScript and fonts ([PAGES.md](PAGES.md)). |
| `migrations/0001_dictionary.sql` | Tables `domains`, `entries` (ids of production), `dictionary_chunks`, `dictionary_current`. |
| `migrations/0002_api_tokens.sql` | Table `api_tokens` of `api-tokens` (only the SHA-256 digest of a key). |
| `tests/pages.rs`, `tests/browser/` | The pages: headers, escaping, numbers (Rust); search, keyboard, theme and CSP in Chromium (Node.js). |
| `tests/recorded/production.json` | 35 answers of the live site (`scripts/recorded/record.py`). |
| `scripts/e2e.sh`, `scripts/cpu.sh` | End-to-end test and CPU measurement under `wrangler dev`. |
| `scripts/e2e-agent.sh`, `scripts/e2e_agent.py` | Keys, limits and the agent surface under `wrangler dev`. |
| `scripts/conformance.sh`, `scripts/conformance/` | The official MCP TypeScript client and python-utcp call the four tools. |
| `scripts/cpu-profile.mjs`, `scripts/profile-top.mjs` | CPU time of each request from the V8 profiler; the time of each function in a kept profile. |

## Keys, limits and the origin

Order of a request (kit README `agent-surface`, step 4): the client at
the outer level, then the key lookup, then the level of the caller. A
refused request costs no key lookup and no dictionary load.

| Level (binding) | Limit | Counted | On a counter failure |
| --- | --- | --- | --- |
| `RATE_LIMIT_SITE` | 300 a minute | client, every request (also the pages) | allow |
| `RATE_LIMIT_ANONYMOUS` | 30 a minute | client without a key | refuse |
| `RATE_LIMIT_KEY` | 120 a minute | key (row id) on the agent surface | refuse |
| `RATE_LIMIT_LEGACY` | 30 a minute | key (row id) on the legacy routes | refuse |

The client is `CF-Connecting-IP` (IPv6 cut to /64 by `rate-limit`). The
counts are approximate and per Cloudflare location (map decision N1). A
key is `ink_live_` and 32 base64url characters; the table holds its
SHA-256 digest, and only rows of the app `inkoranyamuga` that are not
revoked are found. A malformed, unknown, revoked or foreign key is a 401
for every tool (`WWW-Authenticate: Bearer error="invalid_token"`).

**Legacy routes.** They keep the header rules, statuses and bodies of
`requireApiKey`; `src/auth.rs` lists where `api-tokens` reads headers
otherwise (`bearer` in lower case, two spaces, two headers, an empty
header). Differences that remain, by design:

- The outer limit comes first: a client over 300 requests a minute gets
  the 429 body of today, also without a key or with an invalid key (today
  401).
- Today's limit was a sliding window in the memory of one server; now it
  is the binding: a fixed minute per location. The 429 now also has a
  `Retry-After: 60` header (the body is unchanged).
- A failed key lookup is `{"error":"Internal error"}` with 500 (today the
  error page of Next.js).
- "Last used" and the request count of a key are not written (today: on
  each request). Ticket 05 can add `api_tokens::sql::touch`.

**Origin.** The agent surface needs the Worker variable `PUBLIC_ORIGIN`
(`https://` or `http://`, a host and maybe a port). Its links and the MCP
origin rule use it, never the `Host` header. Without it, the surface
answers 500 and the log says `PUBLIC_ORIGIN: Missing`; the other routes
work. `npm run dev` and the scripts pass a local value with `--var`.

## Data in D1

`cargo xtask seed` writes `target/seed/dictionary.sql` from
`data/dictionary.json`: upserts of the 19 domains and 1,356 entries, then
the stored index in 8 pieces of at most 90,000 bytes per statement (D1
accepts 100,000), named by a hash of the text, then the pointer row
`dictionary_current`, then a delete of the pieces of other versions. Each
upsert writes only a changed row, so a second run changes nothing. The
order keeps a half-run seed safe, because the D1 documentation does not
say that a file runs as one transaction.

The Worker reads the pointer row and its pieces in ONE statement, so a seed
that runs at the same time cannot mix versions. It checks the number of
pieces, their order and the length, that the joined bytes are UTF-8, and
`Index::from_stored` checks the text.

The pieces come from D1 as JavaScript strings. The glue does not let
wasm-bindgen copy them as `String`: that copy runs a JavaScript loop over
each character up to the first non-ASCII one, which was 1.0–3.1 ms of the
first request in a new isolate. It keeps each piece as a `JsString`,
encodes it with the runtime's `TextEncoder` and copies the bytes into Wasm
in one step (0.2–0.5 ms). D1 gives a BLOB as an array of numbers, not as
bytes (D1 Worker API, "Type conversion"), so the pieces stay TEXT.

## Isolate rules

- Only a finished index is kept. A failed or cancelled load keeps nothing;
  the next request loads again (`src/cache.rs` tests this natively, and
  `scripts/e2e.sh` with a request before the seed).
- Requests at the same time during the first load each query D1: Workers
  forbid I/O on behalf of another request, so no request waits on the
  promise of another. The first finished build is kept; a later request
  that gets its rows after that takes the kept index and skips its build.
- **A new data version:** an isolate that holds the old index keeps it
  until the isolate ends. A deploy starts new isolates, so: seed, then
  deploy. Without a deploy, old isolates answer with the old data for as
  long as they live.

## Tests

```bash
cargo test -p ink-worker          # native: routes, recorded answers, cache, pieces
bash scripts/e2e.sh               # from crates/ink-worker; wrangler dev on port 8791 (E2E_PORT, E2E_INSPECTOR_PORT)
bash scripts/e2e-agent.sh         # then: keys, limits and the agent surface
bash scripts/conformance.sh       # then: the official MCP client and python-utcp (needs uv)
npm run test:browser              # needs a seeded wrangler dev on BASE_URL (default http://127.0.0.1:8792)
```

Natively, `tests/surface.rs` and `tests/legacy.rs` run the agent surface
and the legacy gate with a counter that counts as the binding does and a
key store on rows that `api_tokens::sql` builds: every limit, a revoked,
unknown, malformed and foreign key, `bearer` in any case and `X-API-Key`,
the outer limit before the lookup, the origin, and no load for a refused
request. `tests/schema.rs` keeps the key migration equal to the schema of
`api-tokens` and each level equal to its binding.

`npm run test:browser` needs Chromium for Playwright once:
`npx playwright install chromium`.

`tests/recorded.rs` compares 33 recorded answers by status and body text;
in each run of rows with an equal headword and score, the rows are sorted
first, because PostgreSQL gives them in no fixed order (28 of 33 are equal
byte for byte). The 2 other recorded answers are the error 500 of
`page=abc` and `limit=`, which now give the default. The e2e test checks
the same 35 answers against the Worker under `wrangler dev`, plus the seed
(twice, no row changes), a load before the seed, 8 parallel first
requests, the key routes and other paths: 74 checks.

## Measurements

Measured on 2026-12-22 on an Apple M5 laptop with `wrangler` 4.176.2
(workerd 1.20261217.1) in local mode. **These are local numbers. A
Cloudflare machine is slower, so they cannot prove that a request stays
under the 10 ms CPU limit of the free plan; a measurement of a deployed
Worker (Workers Logs `cpuTime`) is still open.**

**CPU time per request** (`E2E_PORT=8792 INSPECTOR_PORT=9232 bash
scripts/cpu.sh`, 10 rounds, about one minute): the V8 CPU profiler of the devtools inspector that
`wrangler dev` opens samples the Worker isolate during one request; CPU
time = the samples that are not `(idle)` × the median sample gap (about
78 µs). A request with fewer than 20 gaps uses the gap of the last longer
request (before this rule, a short request with long idle gaps could show
more CPU than wall time). The profiler itself adds a little time. Ten new
isolates, stored form 2, with the web pages in the module: odd rounds make
the first request on the API, even rounds on a page; every round then
measures the same warm requests.

| Request | CPU time |
| --- | --- |
| First request of an isolate, API (`/api/internal/terms?q=computer`: D1 query, copy, read the stored index, search) | 5.13–5.35 ms, median 5.35 ms (5 rounds) |
| First request of an isolate, page (`/?q=computer`: the same, and the HTML page) | 5.20–5.74 ms, median 5.40 ms (5 rounds) |
| Then `/api/internal/terms?q=computer` | 0.53–0.92 ms |
| `q=ikoranabuhanga&limit=100` (50 KB body) | 0.78–0.86 ms (9 rounds; one profile had 1 sample in 39.6 ms of wall time and is left out) |
| `page=14&limit=100` (browse) | 0.20–0.26 ms |
| `/api/internal/domains` | 0.13–0.33 ms |
| `/` (26 KB HTML) | 0.20–0.59 ms |
| `/entry/rcha-it-000988` | 0.20–0.40 ms |
| `/api-docs/reference/get-term` | 0.52–0.66 ms |
| `/sitemap.xml` (89 KB, 1,356 entries) | 0.59–1.88 ms (9 of 10 at most 1.06 ms) |

Before the web pages (ticket 09, 519 KB module), the API first request was
4.45–5.30 ms, median 4.71 ms, and 4.39–5.54 ms in a second run. With stored
form 1 (JSON) it was 7.6–10.9 ms.

Where the first request goes (`CPU_PROFILE_DIR=… bash scripts/cpu.sh`,
then `node scripts/profile-top.mjs <profile>`), by the source of each
sample in four profiles of 4.4–4.7 ms: the Wasm module and its
JavaScript glue (read and check the stored text, check UTF-8, search, JSON
body) 2.5–2.9 ms, of which the Rust code of the `fetch` closure about
2.1 ms; the D1 client (`cloudflare-internal:d1-api`) 0.3–0.5 ms;
`TextEncoder` 0.1–0.2 ms; V8 itself and garbage collection 0.7–0.9 ms;
URL parsing and the rest 0.2–0.3 ms.
As Wasm in Node.js, a cold read of the stored text is 0.94–1.01 ms and the
UTF-8 check 0.2 ms (`crates/ink-core/README.md`).

**`translate`** (ticket 03 adds its route): its first call checks the
stored term order. Measured with a temporary call in the search route
(not committed), it added 1.3–1.5 ms to the first request (5.85–6.64 ms
in 7 of 8 rounds; one round of 10.1 ms had every request twice as slow).
When the list was built at the first call, it added 2.3–4.5 ms.

The Workers documentation allows an isolate to go over the limit now and
then; this is not proven on Cloudflare.

**Start-up** (`npx wrangler check startup`): 3.8 ms active CPU (Wasm
compile and instantiation; the limit for start-up is 1 s). Before the web
pages: 4.5 ms; one run each, so the two are within noise.

**Wall time** under `wrangler dev`, with local D1 and the local proxy (not
a CPU time; for comparison only): first request of an isolate 16–21 ms,
others 1.1–2.0 ms.

**Size:** `build/index_bg.wasm` 801,554 B raw, 272,442 B gzip -9, with
the web pages (askama templates are compiled into the module; before:
519,007 B, 195,328 B gzip); `wrangler deploy --dry-run` reports a total
upload of 820.74 KiB, gzip 280.89 KiB. The Workers limits page (read on
2026-12-22) gives 64 MiB uncompressed on the free plan and no compressed
limit; the files of `public/` are static assets, with their own limits
(20,000 files, 25 MiB each), not part of this size. The stored index is
721,369 B in D1 (8 pieces); the seed file is about 2.5 MB.

### With the agent surface (ticket 03)

Same machine and method, 2026-12-22. The kit crates (`agent-surface`
with `schemars` and `serde_json`, `api-tokens` with `sha2`,
`rate-limit`) about double the Wasm.

| What | Ticket 09 | Ticket 03 |
| --- | --- | --- |
| `build/index_bg.wasm` | 519,007 B raw, 195,328 B gzip -9 | 1,081,006 B raw, 366,173 B gzip -9 |
| Upload (`wrangler deploy --dry-run`) | 544.82 KiB, gzip 204.14 KiB | 1,096.26 KiB, gzip 373.23 KiB |
| Start-up (`wrangler check startup`, 4 runs) | 4.5 ms | 4.8, 5.1, 6.7 ms; one run 15.2 ms |
| First `/api/internal/terms?q=computer` of an isolate (`cpu.sh 10`) | 4.45–5.30 ms, median 4.71 | 5.06–6.26 ms, median 5.35 |
| Warm search / 100-row search / browse / domains | 0.47–0.78 / 0.78–1.19 / 0.16–0.31 / 0.08–0.24 ms | 0.46–0.86 / 0.79–0.95 / 0.19–0.54 / 0.06–0.27 ms |

Agent surface, 5 new isolates (`CPU_STATE=.wrangler/e2e-agent/state
CPU_FRESH_MINUTE=1 CPU_PATHS="…" bash scripts/cpu.sh 5`), anonymous
caller, so each request includes two rate-limit binding calls:

| Request | CPU time |
| --- | --- |
| First `/api/v1/terms?q=computer` of an isolate | 7.15–8.52 ms, median 7.80 (one more profiled round: 6.73) |
| Then `/api/v1/terms?q=computer` | 0.65–0.92 ms |
| `/api/v1/translate?term=computer` (first `translate`: checks the term order) | 2.05–2.24 ms |
| `/api/v1/terms/rcha-it-000988`, `/api/v1/domains` | 0.53–0.61, 0.41–0.53 ms |
| `/llms.txt`, `/utcp`, `/.well-known/agent-card.json` | 0.80–1.02, 1.04–1.32, 0.39–0.53 ms |
| `/api/v1/openapi.json` | 2.84–3.10 ms |

The profile of a first `/api/v1` request shows no single new step: the
cost spreads over more cold Wasm code, the binding calls and the owned
JSON output. **The first request of an isolate on the agent surface is
near the 10 ms limit of the free plan on this machine; a Cloudflare
machine is slower.** Not measured: a deployed Worker.
