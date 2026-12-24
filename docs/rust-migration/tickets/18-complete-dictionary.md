---
type: Ticket
title: "18 — Every entry of the book, with its main term"
description: The dictionary gets the about 265 entries that the old parser lost, and about 210 entries show the main term of the book first and keep the synonym as a synonym.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["17"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-24T17:43:08+09:00" }
---

# 18 — Every entry of the book, with its main term

The owner said yes to both parts on 2026-12-23.

## Why

The old parser (`pipeline/page_rule.py` since ticket 17) takes `Words (words). ` for the start of an entry.
This is wrong in two cases, and it reads each page alone.

1. **Lost entries.** The book has about 1,620 entries, the dictionary 1,356.
   - About 190: an abbreviation in the English or French terms, "Uniform Resource Locator (URL). Fr:", looks
     like a new entry, and the real entry is lost.
   - About 40: the labels of the entry are on two pages.
   - About 30: small differences in the book (a label without a colon, no full stop after a pronunciation).
2. **The synonym as headword.** "Amakuru (amakurû). HI: Imbonwa (imbonwâ). Eng: Data": the parser starts the
   entry at "Imbonwa". About 210 entries have this fault: the main term of the book is not in the data. The
   tool `check_translation` then says `not_found` for a translator who writes "amakuru" for "data".
   About 6 entries have an English or French text as headword ("Internet service provider").

## What to do

**Data**

- One rule finds the entries: `book_entries.py` (ticket 17). The page rule goes away.
- Each entry of the book is in the data once: headword, pronunciation, synonyms (`HI:`), English and French
  terms, domain, definition, page.
- **Entry IDs are public addresses.** An entry that exists keeps its ID, also when its headword changes. A
  new entry gets the next free number after `rcha-it-001356`, in the order of the book. The IDs of the domains
  that exist stay too.
- The headword is the main term of the book. What follows `HI:` is the synonym, in the form that the 33
  entries with a synonym already have.
- The text is the text of the book. No word is written, translated or corrected. An entry that is not
  complete in the book (no headword, no label) is on a short list with the reason, for the owner.

**Search and tools**

- A synonym is found like a headword: in the search of the pages, `/api/v1`, MCP and A2A, in `translate`,
  `find`, `check`, `suggest`, and in the legacy search. **Nobody loses a result:** the old headword of each of
  the 1,356 entries still finds its entry, in first place on the pages and `/api/v1`.
- The legacy routes keep their form and their rules. Only the data in them is more complete.
- The entry page, the result list and the entry column show the synonym where they show it today.
- The comparison with PostgreSQL (`golden/search.json`) tests the algorithm: it keeps its own copy of the
  old data, so that it stays a comparison with recorded results and is not written again by our own code.

**The number of entries**

- No code has the number 1,356 as a fixed text: pages and documents of the API take it from the data.
  Documents that describe the present state get the new number; old tickets and the log are history.
- A check with the book: the number of English labels in the book is the number of entries plus the short
  list. A check in CI without the book: the number of entries, no double ID, no headword that is also only an
  English or French term of the same entry without being in the list of known ones.

**Release without a break**

- The seed is written before the new Worker is deployed. In this time the old Worker reads the new data. So
  the stored form stays readable for the Worker that is live now, or the outcome says how both can run side
  by side. A test proves it.

## Not in this ticket

- An abbreviation as a term of its own ("URL" for "Uniform Resource Locator (URL)").
- Spelling faults of the book, and domains that the book writes in more than one way.

## Done when

- [x] Each entry of the book is in the data once, or on the short list with its reason
- [x] The 1,356 Entry IDs and the domain IDs give the same entry and domain as before (a check)
- [x] "Amakuru", "Aderesi" and "Agashusho nyobora" are headwords, and "Imbonwa", "Indanga" and "Agashusho
      ndanga" are their synonyms; "chatbot", "intranet", "cloud computing" and "digital economy" have an entry
- [x] The old headword of each of the 1,356 entries finds its entry on every route (a test over all of them)
- [x] `check_translation` gives `used` for "data" with "amakuru" and with "imbonwa"
- [x] The comparison with PostgreSQL passes unchanged on its own copy of the old data
- [x] The Worker that is live now reads the new seed (a test, or a safe order of the release)
- [x] Size of the seed and of the Wasm, and the local CPU of a first search, before and after
- [x] The new data is on the preview and on the live site

## Outcome

Branch `feat/complete-dictionary`. The last box (preview and live site) is
not part of this work.

**Data.** The book has 1,625 entries (`verify_book.py` counts the entry
starts of `book_entries.py`, one rule for the whole book; `page_rule.py`
is deleted). The data has 1,624; one entry is on the short list
(`pipeline/short_list.json`): page 204, "Proxy server", no Kinyarwanda
term in the book. `verify_book.py` with the book: 1,624 entries, 0
problems (each old ID keeps its definition and page; each definition
follows its `SH` label).

- 268 new entries, `rcha-it-001357` to `rcha-it-001624`, in book order.
- 236 old entries change: 234 get the main term of the book as headword
  (with its pronunciation; 229 keep the old headword as synonym). The
  others: `rcha-it-000684` loses the synonym "Ekuteri.", which belongs to
  the next entry of the book (now `rcha-it-001509` "Inyumvisho"), and
  `rcha-it-001251` loses the open bracket at the start of its
  pronunciation.
- A field other than headword, pronunciation and synonym changes in 6
  entries. Each mixed two entries of the book: the old parser took the
  headword and definition of one entry and the terms of the next one. Each
  keeps its ID and definition and gets the terms of its own entry; the other
  half is a new entry:

  | ID | Field | Old → new | Other half |
  | --- | --- | --- | --- |
  | rcha-it-000038 | English, French, domain | Tripod → Lightweight directory access protocol (LDAP); domain of the LDAP entry | rcha-it-001365 Amaguru ya kamera |
  | rcha-it-000303 | English | Lens shader → Internet service provider (ISP) | rcha-it-001414 Ikigohe cya kamera |
  | rcha-it-000609 | English | Cursor → Code Division Multiple Access (CDMA) | rcha-it-001495 Intemberezi |
  | rcha-it-000620 | English, French | Audio-editing software → Laser | rcha-it-001500 Intunganyamajwi |
  | rcha-it-001043 | English | QTConnect → PowerPoint (PPT) | rcha-it-001554 Porogaramu ya Kitikonegiti |
  | rcha-it-001116 | English, French | E-mail → Immediate message (IM) | rcha-it-001573 Ubutumwa koranabuhanga |

- Three ways in which the book writes a domain are new; `RAW_DOMAIN_MAP`
  maps them to domains that exist (19 domains, the same IDs).
- The text is the text of the book: the dashes in some headwords, a
  synonym written twice (`rcha-it-000161`), and "????" in
  `rcha-it-001132` stay as printed. Ticket 21 later removes the fill
  dashes of these five headwords by a rule of the pipeline.
- Review files (not in git): `pipeline/build/new_entries.tsv` (268 rows)
  and `pipeline/build/changed_entries.tsv` (236 rows, with a column for
  the other fields that change).

**Check with the fonts of the PDF.** The list of the text in the headword
font has 1,629 items; the data has 1,624 headwords. Page by page, in both
directions, 25 headwords are only in the data and 30 items only in the
list. Each difference has one of these causes:

- 22 letters of the alphabet (A to Z without M, O, Q and X) are printed
  in the same font before the first headword of their letter ("B Bando",
  "J Java", "Z Zebibayiti"; the A item also has the book title).
- One headword in two items: "Icyuma ntangafarang" + "a" (page 39),
  "Kwagura" + "kugabanya" (page 194, "Kwagura / kugabanya").
- "Umuzindaro (" (page 248): the bracket of the pronunciation is in the
  headword font.
- 4 synonyms printed in the headword font: "Impuza" and
  "Inkomatanyanzira" (page 61, `rcha-it-000275` Ihuriro), "Pake" (page
  210, `rcha-it-001031` Paki), "Umuremacyuho" (page 239,
  `rcha-it-001183` Umushimusi).
- Page 111: the pronunciation "ingenamikorere koranabuhanga" of
  `rcha-it-000505` is in the headword font.
- "Mudasobwa ya Makinitoshi" (page 197, `rcha-it-000962`, the first
  headword of M) is printed in another font, so it is not in the list.
- "Proxy server" (short list) has no headword.

**CI check without the book.** `pipeline/check_entries.py` (in CI):
the number of entries is the number of the book minus the short list,
each ID is `rcha-it-` with its place, no label in a field, and no
headword that is only an English or French term of its own entry
(`pipeline/term_headwords.json` holds the known one: Java). On the old
data it finds 5 faults.

**Search.** The simplest design: each name of a synonym gets its own
trigram set (made at the first search, not stored), and the headword
similarity of an entry is the best of its headword and its synonyms. The
exact rule of `ExactFirst` compares each synonym without its
pronunciation. `suggest`, `check_translation` and `find_terms` use the
same split of the synonym. The rank of the other results does not
change.

- Tests: `crates/ink-core/tests/old_headwords.rs` searches each of the
  1,356 old headwords. Pages, `/api/v1`, MCP and A2A (`ExactFirst`): the
  entry is first, or with the other entries that have the same term. Legacy
  (`Similarity`): the entry is on the first page of 100. Suggest: the
  entry is in the 20 suggestions. Six old headwords are not terms of the
  book (five "G" of `rcha-it-000311`–`000315` and the cut text of
  `rcha-it-001093`); their entries are found by the term of the book
  ("2G", "5G", "Ubukungu bushingiye kuri murandasi"). A worker test
  (`tests/synonym_routes.rs`) sends one synonym through the page,
  `/api/v1`, MCP, A2A, suggest and the legacy route.
- The golden test reads `crates/ink-core/tests/golden/dictionary.json`
  (the 1,356 entries before this ticket) and leaves out its synonyms,
  because PostgreSQL did not search them. With the synonyms, 248 of 603
  cases change, so the comparison would no longer test the port.
  `search.json` and the copy are not changed; all cases pass.
- First results that change (4,773 searches: every headword, English and
  French term of the old data; old data with the old rule against new
  data with the new rule): `ExactFirst` 38 (28 now give a new entry, 8 an
  entry with a synonym, 2 other); `Similarity` (legacy) 131 (94 a new
  entry, 33 a synonym, 4 other). Examples: "Cursor" gives
  `rcha-it-001495` Intemberezi, not `000609`; "Electronic mail" gives
  `001573`, not `001116`.

**Pages and answers.** No code has a fixed 1,356; the pages, the guide,
`preflight.sh`, `e2e.sh` and `compare_lib/plan.py` take the number from
the data or the seed report. The guide answers are recorded again; its
example of a word without a term is now "deepfake", because the book has
a term for "chatbot". `tests/recorded/production.json` (answers of the
old site): only the 29 answers that the new data changes are new (a key
`ticket_18` says so). The search texts of the tools and the reference
name the synonym. `scripts/e2e_agent.py`: the File term is now
"Ifishiye", and the legacy check compares the legacy order with the
internal order, not a fixed place.

**Release without a break.** The stored form (`ink-index/2`) and its
writer do not change; the synonym sets are not in it.
`scripts/live-reads-seed.sh` reads the seed of this branch with the
`ink-core` of `origin/main`: 1,624 entries, every Entry ID, and some
searches and `translate` work. Order: seed, then deploy
(`docs/RUNBOOK-CLOUDFLARE.md`, "New dictionary data"). In the minutes
between, the live Worker shows the new data, but its similarity search
does not use the synonyms yet.

**Numbers** (local, Apple laptop, `wrangler dev`; before = `b44025a`):

| | Before | After |
| --- | --- | --- |
| Entries | 1,356 | 1,624 (+19.8%) |
| Stored index | 728,944 B | 913,633 B (+25%) |
| Seed SQL | 2,564,792 B, 9 pieces, 1,388 statements | 3,130,539 B, 11 pieces, 1,658 statements |
| Wasm | 1,932,910 B (gzip 671,572) | 1,936,379 B (gzip 673,031) |
| First request, API (`cpu.sh`, 5 rounds) | median 5.48 ms (5.20–5.63) | median 6.86 ms (6.37–13.07), +25% |
| First request, page (5 rounds) | median 6.07 ms (5.74–9.66) | median 7.39 ms (7.24–11.83), +22% |
| Then `q=computer` | 0.58–1.50 ms | 0.73–2.11 ms |

Native (release, best of 400): reading the stored index takes 27% longer;
a search without synonyms 38% longer (more entries and terms); the
synonym sets cost about 0.11 ms at the first search and 0.04 ms for each
search. The new data costs a little more than 20% more CPU. A stored form
with the synonym sets would save the 0.11 ms but needs a new format and
a release in two steps.

**Checks.** `npm ci` 0; `conformance.sh` 0 (MCP, UTCP, A2A and A2A JS
clients); the gate (ports 8871/9371): every line 0 (size, fmt, clippy for
the host and wasm32, audit, deny, lint, 311 tests, e2e 74 checks, agent,
browser 145 + 88 checks, dry runs of both deploys); pipeline tests 57 OK;
`check_entries.py` and `check_definitions.py` 0 problems;
`scripts/live-reads-seed.sh origin/main` OK.

**Not sure.**

- Leaving out the synonyms in the golden test is a decision of this
  ticket; the owner may prefer another way.
- The headwords with dashes ("Ihuzamiraba---mbonezamunyaruko------")
  are book text; a search for them works, but they look strange.
- The local CPU grows by 22–25%; the free plan on Cloudflare must be
  measured after the release.

### Release (CTO, 2026-12-24)

Live since 00:06 (Asia/Tokyo), version `28b0430c`, commit `ea5a92e`, data version `a6c012f338f13a2c` (1,029 rows
written). A sample of 200 of the 502 new or changed entries is right on the preview and on the live site.
CPU on the preview: 33 to 81 ms for the first requests of an isolate with a search (30 to 46 ms before this
ticket, in fewer measurements); Cloudflare stopped none. Watch it in the daily row of ticket 07.
