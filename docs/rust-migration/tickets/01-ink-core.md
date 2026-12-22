---
type: Ticket
title: "01 — ink-core: dictionary types and search"
description: Cargo workspace, the committed dictionary data, and trigram search that gives the same results as PostgreSQL pg_trgm.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: []
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T09:51:11+09:00" }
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

- [ ] A script runs a throwaway `postgres:16-alpine` container, seeds it with the existing `scripts/seed.ts` rules, and writes golden results: at least 300 queries (English, French, Kinyarwanda, typing errors, one and two letters, accents, apostrophes, punctuation, empty), every letter, every domain, deep pages
- [ ] The golden file is committed and `cargo test` checks ids, order and totals against it without Docker
- [ ] A benchmark reports the time to build the index and to run one search, native and as Wasm
- [ ] fmt, clippy (native and wasm32) with `-D warnings`, tests; files under 300 lines
- [ ] A Rust job in `.github/workflows/ci.yml` runs these checks; the Next.js jobs stay
