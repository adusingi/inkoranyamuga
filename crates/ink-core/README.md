---
type: Readme
title: ink-core
description: Dictionary types and trigram search of Inkoranyamuga, with the same results as the PostgreSQL pg_trgm search of the old app (tag nextjs-final).
---

# ink-core

Maintained by adusingi. AI tools wrote much of the code.

Loads `data/dictionary.json` and searches it in memory. The results are the
results of `src/lib/search.ts` of the old app on PostgreSQL 16
(`postgres:16-alpine`): the same ids, order, scores and totals. The
TypeScript files that this crate names (`src/lib/search.ts`,
`scripts/seed.ts`, `scripts/golden/`) are in git under the tag
`nextjs-final`. The crate has no platform dependency
and builds for `wasm32-unknown-unknown`.

```rust
let dictionary = ink_core::Dictionary::from_json(json)?;
let index = ink_core::Index::new(dictionary.clone());
// The caller names the order: Order::Similarity is that of PostgreSQL,
// Order::ExactFirst puts the entries with exactly the query as a term first.
let options = ink_core::SearchOptions::new(ink_core::Order::ExactFirst);
let page = index.search("ordinateur", &options);
let entries = index.translate("computer"); // Vec<EntryView>

// The form that the seed writes to D1 and the Worker reads back.
let stored: String = index.to_stored();
let same = ink_core::Index::from_stored(stored)?;
// Form 2, for the Workers before ticket 22 (the seed writes both).
let old_form: String = dictionary.to_stored_form_2();
```

## Rules that the port keeps

| Rule | Where |
| --- | --- |
| Domain map, quote rule, ids 1 to 19 in JavaScript sort order; entry id = position in the file | `src/dictionary.rs`, `src/domains.rs` |
| Trigrams of pg_trgm: word split, lower case, padding `"  word "`, legacy CRC-32 for multibyte trigrams, unique set | `src/trigram.rs` |
| Word characters and lower case of musl `iswalnum` / `towlower`, read from the server for every code point | `src/pg_ctype.rs`, `src/pg_ctype_tables.rs` (generated) |
| A synonym (ticket 18, not in the old app): each name of `synonym_kin` has its own trigram set, which the seed writes (a field of the stored index since ticket 22); the headword similarity is the best of the headword and the synonyms | `src/synonym.rs`, `src/search.rs` |
| `similarity > 0.05` in `real` (32-bit): a similarity of exactly 1/20 does not pass | `src/search.rs` |
| Score `(h * 2 + en + fr) / 4` in `double precision` | `src/search.rs` |
| Order: score, then headword in code point order, then entry id | `src/search.rs`, `src/stored/write.rs` |
| `Order::ExactFirst` (not in the old app): the entries with the query as headword, synonym, English or French term, by the key of `translate`, first; then the order above | `src/search.rs`, `src/exact.rs` |
| JavaScript `trim()` for the query, domain and letter | `src/text.rs` |
| `translate`: case, surrounding space, runs of white space and the quote forms of `normalizeQuotes` (and `'`) are ignored | `src/translate.rs` (`term_key`) |
| `find_terms`, `check_translation`, `suggest` (not in the old app): the key of `translate` for a text, with the place of each character; a combining accent joins its letter, U+2010 and U+2011 are `-`, "Pare- feu" is "pare-feu", and the end marks of "Tripod," are left out. Whole words: letters, digits and accents; `-`, `–` and `.` between them join a word, an apostrophe ends it. The search uses the stored term order; about 70 terms with another key in a text are in a small list, made at the first call. `suggest` reads the fill dashes of the book in a prefix ("Ururimi----nyubakankoranabuhanga----") as the space of the headword (ticket 21) | `src/words.rs`, `src/sorted.rs`, `src/find.rs`, `src/check.rs`, `src/suggest.rs`, `src/fill_dashes.rs` |

PostgreSQL returns equal headwords (and equal scores) in no fixed order. The
crate orders them by entry id; the golden file used the same SQL with `e.id`
as the last sort key, and the golden script checked that `search.ts` itself
differed only in the order of such rows.

## Golden results

Two files hold the results of the old search. They were made with the
code of the tag `nextjs-final`: `scripts/golden/run.sh` started a
throwaway `postgres:16-alpine`, created the tables with
`scripts/db-init.sql`, seeded them with `scripts/seed.ts`, and wrote:

- `tests/golden/search.json`: 603 cases (queries in three languages, typing
  errors, one and two letters, accents, apostrophes, punctuation, white space,
  other scripts, every letter, every domain, deep pages, limits), and the
  headword order of all 1,356 rows.
- `tests/golden/dictionary.json`: the data that PostgreSQL searched (1,356
  entries, before ticket 18). The golden test reads this copy, not
  `data/dictionary.json`, and leaves out its synonyms, because the old
  search did not read them.
- `src/pg_ctype_tables.rs`: the character rules of the server.

These files are the reference; do not write them again with the Rust
code. To make them again, check out the tag `nextjs-final` and run its
script (it needs Docker and pnpm). `cargo test` reads them; it needs
neither.

## Stored form

The index is one text and tables of positions into it. `Index::to_stored`
gives that text; `Index::from_stored` keeps it and reads its strings in
place, so a load allocates one table for each kind of position and no
string for a term or an entry. The text (layout in `src/stored/mod.rs`) is
a head `ink-index/3|`, then varints (lengths, counts, ids, the number of
synonyms of each entry, the headword order and the term order of
`translate`), then the trigram postings, then all strings one after the
other. It is 735,061 bytes for the 1,624 entries of ticket 18.

The postings (`src/stored/postings.rs`, ticket 22) are an inverted index:
for each of the 4,112 different trigrams, the fields that have it (109,097
postings). A field is the headword, the English terms or the French terms
of an entry, or one synonym. A search reads only the fields of the
trigrams of its query (about 2,700 for "computer") and counts them, where
form 2 merged the query with every set (about 190,000 steps). The answers
are the same: the counts are the sizes of the same intersections. The
synonym sets are made by the seed, not at the first search.

Form 2 (`ink-index/2|`, tickets 09 to 21: every set in field order, 4
base64 characters for each trigram, 913,608 bytes, no synonym sets) is
what the Workers before ticket 22 read. `Dictionary::to_stored_form_2`
writes it, byte for byte as before, and the seed stores it beside form 3
(`docs/RUNBOOK-CLOUDFLARE.md`, "Stored form 3"); this crate does not read
it.

The reader checks every rule once, so that later reads cannot fail: each
string ends inside the text on a character boundary and the strings end
at its end; ids grow; domains exist; an entry has at most one synonym
for each byte of its synonym text; the trigrams grow, each has at least
one field, its fields grow and exist; the headword order holds each entry
once in the order of the headwords; the term order holds each term once.
The length of each field is counted from the postings. The first
`translate` checks the order of the terms (one comparison for each term,
no allocation) and builds it again if it is wrong.

Entries are `EntryView` values: the field names of `Entry`, with `&str`
for each string and `Terms` (an iterator, `len`, `get`, JSON as an array)
for the term lists. `EntryView::to_entry` gives an owned `Entry`.

Not checked: that a string has the letters that the seed wrote, and that
the postings are the trigrams of the strings. A check of the text hash
(FNV-1a, the data version) would cost 0.8 ms as Wasm; computing the
trigrams again 2.4–2.9 ms. The Worker checks the pieces, their version
and the length of the text.

`tests/damaged.rs` reads randomly damaged texts (cut, changed, put in,
taken out, repeated, moved): an error or an index whose every read works,
never a panic. The golden test runs every case on an index read from
this form too.

## Benchmark

```bash
cargo run --release -p ink-core --example bench
cargo build --release -p ink-core --example bench --target wasm32-wasip1
node scripts/bench-wasm.mjs
```

Medians on an Apple M5 laptop (2026-12-22, stored form 2, 1,356 entries;
ticket 22 has the numbers of form 3 in a new isolate). Other work ran on
the laptop, so the numbers vary from run to run; the table gives the
range of five runs.

| Step | Native | Wasm (Node.js 26, V8) |
| --- | --- | --- |
| First load of a new process, cold: read the stored form | 0.27–0.42 ms | 0.94–1.01 ms |
| Read the stored form, warm | 0.22–0.33 ms | 0.25–0.27 ms |
| First `translate` after a cold load (checks the term order) | 0.32–0.46 ms | 1.06–1.23 ms |
| Parse the source JSON | 3.99–4.16 ms | 3.62–3.88 ms |
| Build the index from the source (`Index::new`, seed and tests only) | 1.88–2.02 ms | 2.25–2.35 ms |
| Search `computer` (378 results) | 0.09–0.10 ms | 0.13–0.17 ms |
| Search `ikoranabuhanga` (602 results) | 0.16–0.23 ms | 0.23–0.30 ms |

Stored form 1 (JSON) took 2.3–3.3 ms for the cold first load as Wasm,
and 1.4–1.6 ms warm; before it had the trigram sets, 4.1–7.0 ms.
