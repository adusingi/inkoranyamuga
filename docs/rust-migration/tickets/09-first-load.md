---
type: Ticket
title: "09 — A cheaper first request"
description: Read the stored dictionary in place, so that the first request of a new isolate stays well below the 10 ms CPU limit of the free plan.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["02"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T11:34:41+09:00" }
---

# 09 — A cheaper first request

Part of [the map](../map.md).

The first request of a new isolate used 7.9 to 10.9 ms of CPU in five local rounds of the CTO review (ticket 02 measured 7.6 to 9.3 ms). The free plan allows 10 ms, and a Cloudflare machine is slower than the test computer. Most of the time goes to about 13,000 small strings that the reader allocates.

## Scope

- Profile the first request first: D1 answer, copy to Wasm, parse, index, search.
- A stored form that the reader uses in place: one text that the index owns, with positions, and no allocation for each term or entry. The headword order and the first letters are stored too, if the profile shows that they matter.
- Entries are read through a borrowed view with the field names of today, so that the routes and the pages keep their shape.
- The rules of ticket 02 stay: a cut, mixed or damaged text is refused, never read wrongly; D1 keeps the data; the seed is idempotent and safe when it stops halfway.

## Done when

- [x] All golden cases and recorded answers pass on the new form
- [x] Ten rounds of `scripts/cpu.sh`: the median of the first request is at most 5 ms and no round is above 7 ms, or the outcome shows with a profile why this is not possible
- [x] Damaged input gives an error and never a panic

## Outcome

### Profile first (stored form 1, `scripts/cpu.sh`, 3 rounds: 8.5–11.4 ms)

| Step | CPU | What it was |
| --- | --- | --- |
| D1 client in JavaScript (`all`, `_send`, `toJson`) | 0.9–1.3 ms | Not ours; it stays. |
| Copy of the pieces from JavaScript to Wasm | 1.0–3.1 ms | wasm-bindgen copies a `String` with a JavaScript loop over each character up to the first non-ASCII one; the trigram pieces are all ASCII, and the loop runs cold in a new isolate. |
| JSON parse into about 13,000 `String`s | about 2.5 ms | The allocations. |
| Trigram decode | 0.5–0.9 ms | A checked iterator per character. |
| Headword sort | 0.4–0.6 ms | |
| Search and body | about 0.4 ms | |

The copy alone, fixed first, brought the median to 7.6 ms: not enough.
So both changes were needed.

### What changed

- **Copy:** the glue keeps each D1 piece as a `JsString`, encodes it with
  the runtime's `TextEncoder` and copies the bytes in one step; `join`
  checks UTF-8 once. New direct dependencies of the wasm32 glue:
  `js-sys`, `wasm-bindgen` (already in the lock file through `worker`).
  D1 gives a BLOB as an array of numbers (D1 Worker API, "Type
  conversion", read on 2026-12-22), so the pieces stay TEXT.
- **Stored form 2** (`crates/ink-core/src/stored/`): `ink-index/2|` +
  varints (lengths, counts, ids, headword order, term order) + `|` +
  trigrams + `|` + all strings. 721,369 B, 8 pieces (form 1: 753,801 B,
  9 pieces). The index keeps the text; tables: string bounds, one record
  per entry, trigrams, headword order, term order. No `unsafe`, no
  self-reference.
- **Checks at load, once:** every bound in range and on a character
  boundary (order holds by construction: lengths), strings end at the end
  of the text, text ≤ 4 GiB, ids grow, domains 1, 2, 3 … and known,
  trigram counts fit and each set sorted and unique, headword order is
  each entry once and sorted (one comparison per entry), term order is
  each term once. Cost: a cold read is 0.94–1.01 ms as Wasm in Node.js
  (warm 0.25 ms); form 1 was 2.3–3.3 ms.
- **Headword order** is stored (the sort was 0.4–0.6 ms). The first
  letters are computed at load (cheap; not stored).
- **`translate`:** its first call built the list in 2.3–4.5 ms in the
  Worker (above 3 ms), so the term order is stored. The first call checks
  the order (one comparison per term, no allocation) and builds it again
  if it is wrong. Now +1.3–1.5 ms to the request with that first call.
- **Doc link:** `LoadError` names `Index::to_stored`; `cargo doc` with
  `-D warnings` gives no warning (also with private items).
- **Scripts:** `cpu.sh` takes `INSPECTOR_PORT` and `CPU_PROFILE_DIR`;
  new `profile-top.mjs`; `cpu-profile.mjs` fix: a short request used its
  own median gap, which gave CPU above wall time (up to 54 ms for 0.1 ms).

### API for the merge with ticket 04

- `Hit<'a> { entry: EntryView<'a>, score: Option<f64> }` (Copy);
  `SearchPage<'a>`, `Index::search` unchanged.
- `EntryView<'a>`: `id`, `entry_id: &str`, `headword_kin: &str`,
  `pronunciation: Option<&str>`, `synonym_kin: Option<&str>`,
  `english_terms: Terms<'a>`, `french_terms: Terms<'a>`,
  `definition_kin: &str`, `source_page`, `source_year`, `domain_id`;
  `to_entry() -> Entry`.
- `Terms<'a>` (Copy): `iter()`, `len()`, `is_empty()`, `get(i)`,
  `IntoIterator`, `Serialize` as a JSON array, `Debug`, `PartialEq`.
- `Index`: `new(Dictionary)`, `from_stored(String)`, `to_stored()`,
  `entries()`, `domains() -> &[Domain]`, `domain(id)`, `len()`,
  `is_empty()`, `translate(&str) -> Vec<EntryView>`. Removed:
  `dictionary()`, `to_stored_json`, `from_stored_json`.
- `Dictionary`, `Entry`, `Domain` unchanged (source and seed).
- `ink-worker`: `body::search_page(&Index, …)`, `body::entry(&Index,
  &EntryView)`, `body::domains(&[Domain])`; `seed::seed(&Dictionary)`.

### Checks (local, Apple M5, wrangler 4.176.2)

- `cargo fmt --check`; clippy native and wasm32 with `-D warnings`;
  `cargo test --workspace`: 66 passed, 0 failed (all 603 golden cases on
  a built and on a read index; 33 recorded answers); `cargo xtask seed`;
  `cargo doc` with `-D warnings`; `cargo audit`: only the allowed
  `chrono` warning of before.
- `E2E_PORT=8793 bash scripts/e2e.sh`: 74 of 74.
- `E2E_PORT=8793 INSPECTOR_PORT=9233 bash scripts/cpu.sh 10`, first
  request: 4.45–5.30 ms, median 4.71 ms; a second run of ten: 4.39–5.54
  ms, median 4.53 ms. Warm: 0.47–0.78 / 0.78–1.19 / 0.16–0.31 /
  0.08–0.24 ms. Start-up 4.5 ms. Wasm 519,007 B (195,328 B gzip).
  Details and the split of the first request: `crates/ink-worker/README.md`.
- Fuzz (`tests/damaged.rs`, 60 s in release): 3,752,418 damaged small
  texts and 3,029 damaged whole texts; errors or working indexes, no
  panic. `cargo test` runs 620 of them.

### Not verified, and choices for the CTO

- Local numbers only; a Cloudflare machine is slower (the preview of
  ticket 06 measures `cpuTime`).
- A changed letter inside a string, or a trigram set that does not match
  its strings, reads as a valid index (as in form 1). A hash check of the
  text would cost 0.8 ms as Wasm.
- The term order is checked at the first `translate`, not at load, to
  keep the first search cheap; a wrong order is rebuilt, not refused.
- The `translate` cost in the Worker comes from a temporary call in the
  search route (not committed); ticket 03 adds the route.
- The comment of `migrations/0001_dictionary.sql` names the new method
  (comment only; no schema change).

### CTO review

All checks run again: formatting, clippy native and wasm32, audit, documentation, 66 tests, end-to-end 74 of 74, Next.js lint and types. Ten rounds of `scripts/cpu.sh`: first request 4.52 to 4.99 ms, median 4.67 ms. The two choices are accepted: no hash check of the text, and the term order is checked at the first `translate`.
