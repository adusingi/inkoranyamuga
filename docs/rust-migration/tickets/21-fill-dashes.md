---
type: Ticket
title: "21 — Main terms without the fill dashes of the book"
description: Five main terms have the fill dashes of the book; the dictionary shows the term without them, as the pronunciation of the book does.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["18"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T21:22:04+09:00" }
---

# 21 — Main terms without the fill dashes of the book

Ticket 18 kept five headwords as the book prints them, with dashes that fill the line. The CTO recommended to remove
them; on 2026-12-24 the owner said "finish everything". The live release needs a yes.

**The rule comes from the book:** the pronunciation of each has a space where the middle dashes are, and nothing at the
end.

| Entry | Now | Pronunciation in the book | New headword |
| --- | --- | --- | --- |
| 000120 | Ibiro—koranabuhanga-- | ibiro kôranabûhaânga | Ibiro koranabuhanga |
| 001010 | Musomambikamakuru---ruziga | musomambîikamâkurû ruzîga | Musomambikamakuru ruziga |
| 001406 | Ihuzamiraba---mbonezamunyaruko------ | ihûuzamirâba mbônezamûnyaruko | Ihuzamiraba mbonezamunyaruko |
| 001407 | Ihuzamiyoboro---y’itumanaho | ihuuzamiyoboro y’îitûmanahô | Ihuzamiyoboro y’itumanaho |
| 001604 | Ururimi----nyubakankoranabuhanga---- | ururîmi nyûbakankôranabûhaânga | Ururimi nyubakankoranabuhanga |

## Done when

- [x] The pipeline makes these five headwords by a rule, and a check fails when a headword has fill dashes or when its
      words are not those of its pronunciation for these entries
- [x] No other field and no Entry ID changes; a normal hyphen inside a word stays
- [x] A search for the old text, copied with its dashes, still finds the entry
- [x] The order of the letters and the sitemap are right; the live Worker reads the new seed
- [x] All checks pass; preview; live after a yes of the owner (2026-12-24 21:15, version 515d50af)

## Outcome

Branch `fix/fill-dashes`. The last box (preview and live site) is not part of this work; the checks of this branch
pass (see below).

**The rule** (`pipeline/entry_fields.py`, `without_fill_dashes`, used only for the headword): a run of fill dashes
between two letters (two or more `-`, or one `—`) becomes one space; two or more `-` after the last letter go away. A
single `-` (`E-imeli`), a dash between spaces and a dash at the start stay (tests in `test_entry_fields.py`). The test
of ticket 18 that kept the dashes now proves that `names()` still reads them as part of the name and that the headword
has none.

**The check** (`pipeline/check_entries.py`, in CI): no headword has fill dashes, and the five entries of the table
have the words of their pronunciation (lower case, without accents and long vowels: `kôranabûhaânga` is
`koranabuhanga`). On the data before this ticket it finds 5 faults; on the new data 0. The words check is only for the
five: 86 other headwords differ from their pronunciation in the book.

**The data.** `parse_entries.py` and `validate_entries.py` (the steps of `run.sh` after the text extraction) on the
book text: "0 new, 5 changed". `git diff --numstat data/dictionary.json` is `5 5`: the five `headword_kin` lines of the
table. A field-by-field comparison of all 1,624 entries finds no other change, the Entry IDs are the same and in the
same order, and `short_list.json` does not change. `verify_book.py` against the old data: 0 problems. No synonym,
definition or term of the data had fill dashes.

**The search for the old text.** The search already found it: the trigrams read a dash as a space, so the text of the
book and the new headword have the same trigrams, and each of the five is first with `ExactFirst` (pages, `/api/v1`,
MCP; A2A calls the same tool) and with `Similarity` (legacy). `suggest` did not: it compares the start of the key, and the key keeps the
dashes. The test of ticket 18 `every_old_headword_suggests_its_entry` failed for `rcha-it-000120` and `rcha-it-001010`.
The change: `suggest` reads its prefix with the rule of the pipeline (`crates/ink-core/src/fill_dashes.rs`). It does
nothing to a prefix without `--` or `—`, and no term of the data has fill dashes, so before the change such a prefix
matched nothing; every other suggestion is the same. `translate_term` and `check_translation` compare exact terms and
English or French text; they do not change.

- Tests: `crates/ink-core/tests/fill_dashes.rs` (the five headwords; old text and new headword first in both orders and
  in `suggest`), `crates/ink-worker/tests/fill_dash_routes.rs` (the old text through the search page, `/api/v1/terms`,
  MCP `search_terms`, `/api/v1/suggest` and the legacy `/api/terms`: the entry is first).
- Comparison, old data against new data (7,910 queries: every headword, synonym, English and French term, the first
  four letters of each headword, and the single words of the five): the first 20 results of `ExactFirst` and
  `Similarity` do not change for any query. `suggest` changes for 17 queries, each on one of the five entries: the
  term without dashes, a place by its shorter length, and the new headword that now suggests itself.

**Letter order and sitemap.** Of the 1,624 entries in headword order, only `rcha-it-001604` moves: "Ururimi
nyubakankoranabuhanga" now comes just before "Ururimi nyubakankoranabuhanga rwagutse" (before: after "Ururimi
shingiro"). The other four keep their place. The sitemap lists the entries by ID: no change.
`bash scripts/live-reads-seed.sh origin/main`: the `ink-core` of `origin/main` reads the seed of this branch, 1,624
entries.

**Answers and documents.** The guide recorder (`GUIDE_RECORD=1`) changed one word in `guide/recorded.rs`: the headword
of `rcha-it-001407` in the answer to "network". `crates/ink-core/tests/golden/dictionary.json` and
`tests/recorded/production.json` do not change (neither has the new headwords). The numbers of entries do not change.
The note of ticket 18, `pipeline/README.md` and `crates/ink-core/README.md` name the rule.

**Checks.** Pipeline tests: 62 OK. `check_entries.py` and `check_definitions.py`: 0 problems. The gate (ports
8871/9371): every line 0 (size, fmt, clippy for the host and wasm32, audit, deny, actionlint, lint, config, scripts,
336 tests, e2e 74 checks, agent 101 + 25 A2A + 121 guide checks, browser 145 + 95 checks, dry runs of both deploys).
Wasm 1,997,847 B (gzip 690,520). The first run of the gate found one clippy fault in the new test; it is fixed.
`bash scripts/live-reads-seed.sh origin/main`: OK.

**Not sure.**

- The rule of the search is only in `suggest`. A person who types a fill dash in a text for `find_terms` or
  `check_translation` gets the old answer; no term has such dashes, so I did not change these tools.
- A prefix that ends in two `-` after a letter ("Ibiro--") now suggests like "Ibiro"; before, it gave nothing.

