---
type: Readme
title: ink-worker
description: The Cloudflare Worker of Inkoranyamuga in Rust; it loads the dictionary from D1 once per isolate and answers the dictionary routes of the Next.js app with the same JSON, with its tests and its CPU and size measurements.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T10:52:00+09:00" }
---

# ink-worker

The Worker reads the stored search index (`ink_core::Index::to_stored_json`)
from D1 at the first request of an isolate, keeps it in memory, and
answers:

| Route | Answer |
| --- | --- |
| `GET /api/internal/terms`, `/api/internal/domains` | The JSON of the Next.js routes, field order and number format included. |
| `GET /api/terms`, `/api/terms/{id}`, `/api/domains` | 401 with the bodies of `requireApiKey`. The key check comes in ticket 03; the bodies behind it are ready and tested. |
| Other paths; methods other than GET and HEAD | 404 or 405, `{"error": …}`. |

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
| `src/glue.rs` | The only wasm32 file: `fetch` event, D1, response. |
| `migrations/0001_dictionary.sql` | Tables `domains`, `entries` (ids of production), `dictionary_chunks`, `dictionary_current`. |
| `tests/recorded/production.json` | 35 answers of the live site (`scripts/recorded/record.py`). |
| `scripts/e2e.sh`, `scripts/cpu.sh` | End-to-end test and CPU measurement under `wrangler dev`. |

## Data in D1

`cargo xtask seed` writes `target/seed/dictionary.sql` from
`data/dictionary.json`: upserts of the 19 domains and 1,356 entries, then
the stored index in 9 pieces of at most 90,000 bytes per statement (D1
accepts 100,000), named by a hash of the text, then the pointer row
`dictionary_current`, then a delete of the pieces of other versions. Each
upsert writes only a changed row, so a second run changes nothing. The
order keeps a half-run seed safe, because the D1 documentation does not
say that a file runs as one transaction.

The Worker reads the pointer row and its pieces in ONE statement, so a seed
that runs at the same time cannot mix versions. It checks the number of
pieces, their order and the length, and `Index::from_stored_json` checks
the text.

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
bash scripts/e2e.sh               # from crates/ink-worker; wrangler dev on port 8791
```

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

**CPU time per request** (`bash scripts/cpu.sh 6`): the V8 CPU profiler of
the devtools inspector that `wrangler dev` opens (port 9229) samples the
Worker isolate during one request; CPU time = the samples that are not
`(idle)` × the median sample gap (about 65 µs). The profiler itself adds a
little time. Six new isolates:

| Request | CPU time |
| --- | --- |
| First request of an isolate (`q=computer`: D1 query, read the stored index, search) | 7.6–9.3 ms |
| Then `q=computer` | 0.8–0.9 ms |
| `q=ikoranabuhanga&limit=100` (50 KB body) | 1.0–1.2 ms |
| `page=14&limit=100` (browse) | 0.2 ms |
| `/api/internal/domains` | 0.1 ms |

The first request is near the 10 ms limit. In one profile: reading the
JSON into Rust values about 2.3 ms, the rest of the index build and the
search about 1.5 ms, the trigram decode 0.8 ms, the copy of the 754 KB of
text from JavaScript into Wasm 1.0 ms, the D1 client in JavaScript about
1 ms, V8 itself 0.8 ms. The stored form already skips the trigram
extraction (2.4–2.9 ms in Node.js, see `crates/ink-core/README.md`). A
format without JSON would save about 0.5 ms (a measured split of the same
fields, cold, in Node.js: 0.96 ms), because most of the cost is the 13,000
strings that each format allocates; so the format stays JSON. The Workers
documentation allows an isolate to go over the limit now and then; the
first request of an isolate is such a case, but this is not proven on
Cloudflare.

**Start-up** (`npx wrangler check startup`): 4.9 ms active CPU (Wasm
compile and instantiation; the limit for start-up is 1 s).

**Wall time** under `wrangler dev`, with local D1 and the local proxy (not
a CPU time; for comparison only): first request of an isolate 19–23 ms,
others 1.1–2.3 ms.

**Size:** `build/index_bg.wasm` 564,639 B raw, 210,925 B gzip -9;
`wrangler deploy --dry-run` reports a total upload of 588.83 KiB, gzip
220.00 KiB (the free plan accepts 3 MB compressed). The stored index is
753,801 B in D1 (9 pieces); the seed file is about 2.6 MB.
