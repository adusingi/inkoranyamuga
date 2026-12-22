---
type: Ticket
title: "01 — ink-core: dictionary types and search"
description: Cargo workspace, the committed dictionary data, and trigram search that gives the same results as PostgreSQL pg_trgm.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: []
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T10:17:09+09:00" }
---

# 01 — ink-core: dictionary types and search

Part of [the map](../map.md).

## Scope

- A Cargo workspace beside the Next.js app: `Cargo.toml`, `rust-toolchain.toml` (1.99.1, target `wasm32-unknown-unknown`), lints as in the kit (`unsafe_code = forbid`, `unwrap_used` and `expect_used` warn). The Next.js app must still build.
- Commit `data/dictionary.json` (1,356 entries, published by RCHA). Update `.gitignore`, `data/README.md`, `pipeline/README.md`, `README.md` and `NOTICE`, which say that the data is not in the repository. State the source plainly; imply no partnership.
- `crates/ink-core`, no Workers dependency, builds for wasm32:
  - Load: the raw JSON entry to a normalized `Entry`, with the domain map and the quote rule of `scripts/seed.ts` (40 raw names to 19 names; ids 1 to 19 in the order of the sorted names, as in production).
  - Search equal to `src/lib/search.ts`: score `(headword * 2 + english + french) / 4`, filter `similarity > 0.05` on any field, order by score descending then headword, then a stable tie-break; letter browse; domain filter; page and limit rules; totals.
  - Trigrams equal to `pg_trgm` on PostgreSQL 16: word split, lower case, padding, unique set, 32-bit float similarity.
  - Order of headwords: production uses the `postgres:16-alpine` image, and its first 100 rows are in code point order. Prove the order for all rows.
  - `translate`: exact match of an English or French term (case and surrounding space ignored) to the Kinyarwanda entries. 61 English terms occur in more than one entry: return all of them.
- The index is built once and then searched; no allocation per entry in the hot path where this is simple to avoid.

## Done when

- [x] A script runs a throwaway `postgres:16-alpine` container, seeds it with the existing `scripts/seed.ts` rules, and writes golden results: at least 300 queries (English, French, Kinyarwanda, typing errors, one and two letters, accents, apostrophes, punctuation, empty), every letter, every domain, deep pages
- [x] The golden file is committed and `cargo test` checks ids, order and totals against it without Docker
- [x] A benchmark reports the time to build the index and to run one search, native and as Wasm
- [x] fmt, clippy (native and wasm32) with `-D warnings`, tests; files under 300 lines
- [x] A Rust job in `.github/workflows/ci.yml` runs these checks; the Next.js jobs stay

## Outcome

- `Cargo.toml` (workspace), `rust-toolchain.toml` (1.99.1; targets
  `wasm32-unknown-unknown` and `wasm32-wasip1`, the second for the Wasm
  benchmark), `crates/ink-core`. `data/dictionary.json` is committed; the
  READMEs, `NOTICE`, `docs/PLANNING.md` and `docs/RUNBOOK.md` say so.
- `scripts/golden/run.sh` starts `postgres:16-alpine` (16.15, musl 1.2.6,
  locale `en_US.utf8`) with `scripts/db-init.sql`, runs `scripts/seed.ts`, and
  writes `crates/ink-core/tests/golden/search.json` (603 cases; 452 of them
  meet a similarity of exactly 1/20) and `src/pg_ctype_tables.rs`. It checks
  each case against `search()` of `search.ts` too: totals, headwords and
  scores are equal; only rows with an equal headword and score change places.
- Headword order: the script proves that `en_US.utf8` order equals
  `COLLATE "C"` order for all 1,356 rows, and `cargo test` checks the crate
  order against it.
- Facts from the source and the server: the score is `double precision`
  (`real * 2` resolves to `float48mul`); the filter compares as `real`
  (postgres.js sends numbers untyped); musl's `iswalnum` and `towlower` differ
  from Rust's Unicode tables in 24,589 and 125 code points, so the crate uses
  tables read from the server. A one-time check of `show_trgm` for every code
  point (not committed, 1.1 million rows) matched.
- Live site: 30 requests; all totals equal, 27 in the same order, 3 differ
  only in rows with an equal headword and score.
- Deviation: 60 English terms (case and space ignored) belong to more than one
  entry, not 61. The 61st, `Computability Theory`, is twice in one entry.
- Benchmark: index build 1.3 ms native, 1.7 ms Wasm; one search 0.1 to
  0.25 ms (`crates/ink-core/README.md`).
