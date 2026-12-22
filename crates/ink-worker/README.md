---
type: Readme
title: ink-worker
description: The Cloudflare Worker of Inkoranyamuga in Rust; it loads the dictionary from D1 once per isolate, answers the dictionary routes of the Next.js app with the same JSON and draws the web pages, with its tests and its CPU and size measurements.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T13:26:17+09:00" }
---

# ink-worker

The Worker reads the stored search index (`ink_core::Index::to_stored`)
from D1 at the first request of an isolate, keeps it in memory, and
answers:

| Route | Answer |
| --- | --- |
| `GET /api/internal/terms`, `/api/internal/domains` | The JSON of the Next.js routes, field order and number format included. |
| `GET /api/terms`, `/api/terms/{id}`, `/api/domains` | 401 with the bodies of `requireApiKey`. The key check comes in ticket 03; the bodies behind it are ready and tested. |
| `GET /`, `/entry/{id}`, `/about`, `/contact`, `/get-api-key`, `/api-docs/…`, `/sitemap.xml`, `/robots.txt` | The web pages, drawn with askama; see [PAGES.md](PAGES.md). |
| Other paths under `/api`; methods other than GET and HEAD | 404 or 405, `{"error": …}`. Other paths outside `/api` get the 404 page. |

One change to today: a `page` or `limit` that is not a number gives the
default (today: error 500). A failed load gives the generic 500 body of the
route (`{"error":"Search failed"}` and so on); the log names the step, never
SQL or data.

## Files

| File | What it does |
| --- | --- |
| `src/routes.rs` | The routes as plain functions: request in, status and body out. |
| `src/params.rs`, `src/body.rs`, `src/auth.rs` | Query string (`URLSearchParams`, `parseInt`), JSON bodies, key gate. |
| `src/chunks.rs` | The D1 query and the check of the pieces. |
| `src/cache.rs` | The index of one isolate. |
| `src/glue.rs` | The only wasm32 file: `fetch` event, D1 (each piece copied with `TextEncoder`), response. |
| `src/pages/`, `templates/`, `public/` | The web pages: routes and views, askama templates, CSS, JavaScript and fonts ([PAGES.md](PAGES.md)). |
| `migrations/0001_dictionary.sql` | Tables `domains`, `entries` (ids of production), `dictionary_chunks`, `dictionary_current`. |
| `tests/pages.rs`, `tests/browser/` | The pages: headers, escaping, numbers (Rust); search, keyboard, theme and CSP in Chromium (Node.js). |
| `tests/recorded/production.json` | 35 answers of the live site (`scripts/recorded/record.py`). |
| `scripts/e2e.sh`, `scripts/cpu.sh` | End-to-end test and CPU measurement under `wrangler dev`. |
| `scripts/cpu-profile.mjs`, `scripts/profile-top.mjs` | CPU time of each request from the V8 profiler; the time of each function in a kept profile. |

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
npm run test:browser              # from crates/ink-worker; needs a seeded wrangler dev on BASE_URL (default http://127.0.0.1:8792)
```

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
