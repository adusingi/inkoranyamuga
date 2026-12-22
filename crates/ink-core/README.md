---
type: Readme
title: ink-core
description: Dictionary types and trigram search of Inkoranyamuga, with the same results as the PostgreSQL pg_trgm search of the Next.js app.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T10:14:39+09:00" }
---

# ink-core

Loads `data/dictionary.json` and searches it in memory. The results are the
results of `src/lib/search.ts` on PostgreSQL 16 (`postgres:16-alpine`):
the same ids, order, scores and totals. The crate has no platform dependency
and builds for `wasm32-unknown-unknown`.

```rust
let index = ink_core::Index::new(ink_core::Dictionary::from_json(json)?);
let page = index.search("ordinateur", &ink_core::SearchOptions::default());
let entries = index.translate("computer");
```

## Rules that the port keeps

| Rule | Where |
| --- | --- |
| Domain map, quote rule, ids 1 to 19 in JavaScript sort order; entry id = position in the file | `src/dictionary.rs`, `src/domains.rs` |
| Trigrams of pg_trgm: word split, lower case, padding `"  word "`, legacy CRC-32 for multibyte trigrams, unique set | `src/trigram.rs` |
| Word characters and lower case of musl `iswalnum` / `towlower`, read from the server for every code point | `src/pg_ctype.rs`, `src/pg_ctype_tables.rs` (generated) |
| `similarity > 0.05` in `real` (32-bit): a similarity of exactly 1/20 does not pass | `src/search.rs` |
| Score `(h * 2 + en + fr) / 4` in `double precision` | `src/search.rs` |
| Order: score, then headword in code point order, then entry id | `src/index.rs` |
| JavaScript `trim()` for the query, domain and letter | `src/text.rs` |

PostgreSQL returns equal headwords (and equal scores) in no fixed order. The
crate orders them by entry id; the golden file uses the same SQL with `e.id`
as the last sort key, and the golden script checks that `search.ts` itself
differs only in the order of such rows.

## Golden results

`scripts/golden/run.sh` starts a throwaway `postgres:16-alpine` (port
55436), creates the tables with `scripts/db-init.sql`, seeds them with
`scripts/seed.ts`, and writes:

- `tests/golden/search.json`: 603 cases (queries in three languages, typing
  errors, one and two letters, accents, apostrophes, punctuation, white space,
  other scripts, every letter, every domain, deep pages, limits), and the
  headword order of all 1,356 rows.
- `src/pg_ctype_tables.rs`: the character rules of the server.

`cargo test` reads these files; it does not need Docker.

## Benchmark

```bash
cargo run --release -p ink-core --example bench
cargo build --release -p ink-core --example bench --target wasm32-wasip1
node scripts/bench-wasm.mjs
```

Medians on an Apple M-series laptop (2026-12-22):

| Step | Native | Wasm (Node.js 26, V8) |
| --- | --- | --- |
| Parse the JSON | 4.8 ms | 3.7 ms |
| Build the index | 1.3 ms | 1.7 ms |
| Search `computer` (378 results) | 0.09 ms | 0.17 ms |
| Search `ikoranabuhanga` (602 results) | 0.16 ms | 0.25 ms |
