---
type: Readme
title: ink-core
description: Dictionary types and trigram search of Inkoranyamuga, with the same results as the PostgreSQL pg_trgm search of the Next.js app.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T10:28:00+09:00" }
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

// The form that the seed writes to D1 and the Worker reads back.
let stored = index.to_stored_json();
let same = ink_core::Index::from_stored_json(&stored)?;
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
| `translate`: case, surrounding space, runs of white space and the quote forms of `normalizeQuotes` (and `'`) are ignored | `src/index.rs` (`term_key`) |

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

## Stored form

`Index::to_stored_json` writes the normalized entries and domains as JSON
arrays without field names, and the trigram sets of every field (4 base64
characters for each 24-bit trigram). `Index::from_stored_json` reads it
without the trigram extraction, the larger part of `Index::new`, and checks
the format number, the ids, the domain of each entry and that each set is
sorted and unique. The text is about 754 KB (the source file is 917 KB).
The golden test runs every case on an index read from this form too.

## Benchmark

```bash
cargo run --release -p ink-core --example bench
cargo build --release -p ink-core --example bench --target wasm32-wasip1
node scripts/bench-wasm.mjs
```

Medians on an Apple M5 laptop (2026-12-22). Other work ran on the laptop,
so the numbers vary by up to two times from run to run; the table gives
the range of five runs where they differ.

| Step | Native | Wasm (Node.js 26, V8) |
| --- | --- | --- |
| First load of a new process, cold: read the stored form and build the index | 1.4–2.4 ms | 2.3–3.3 ms |
| Read the stored form, warm | 1.3–1.8 ms | 1.4–1.6 ms |
| Parse the source JSON | 4.3–5.0 ms | 3.6–4.1 ms |
| Build the index from the source | 1.4–1.5 ms | 1.5–1.7 ms |
| Search `computer` (378 results) | 0.09–0.18 ms | 0.17 ms |
| Search `ikoranabuhanga` (602 results) | 0.16–0.20 ms | 0.25–0.32 ms |

Before the stored form had the trigram sets, the cold first load as Wasm was
4.1–7.0 ms (the trigram extraction alone 2.4–2.9 ms).
