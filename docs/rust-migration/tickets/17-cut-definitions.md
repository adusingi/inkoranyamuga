---
type: Ticket
title: "17 — Complete definitions"
description: About 80 definitions stop at the end of a page of the book or run into the next entry; the parser reads the pages as one text, and each definition becomes the full text of the book.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["14"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T21:47:52+09:00" }
---

# 17 — Complete definitions

The owner asked for this on 2026-12-23. A teaching agent gives the definition of the book. For about 80
entries it gives half a sentence, or a definition with the start of another entry in it.

## Cause

`pipeline/parse_entries.py` reads each page alone. The committed `data/dictionary.json` is exactly its
result. Two faults follow:

1. **Cut at the page end.** The rest of the definition is at the top of the next page and is lost.
   76 definitions do not end with a full stop, and most of them have this fault. Some cut definitions do
   end with a full stop, because a sentence ended at the page end (`rcha-it-000201`, `rcha-it-001028`).
2. **The next entry is in the definition.** The book has no full stop after some pronunciations
   ("Amaguru ya kamera (amaguru ya kamera) Eng: Tripod"), so the parser does not see a new entry. The
   definition then ends with the headword and the pronunciation of the next entry
   (`rcha-it-000038`, `rcha-it-000103`; about 14 to 20 entries).

## What to do

- The parser reads the pages as one text, without the page headers, the page numbers and the letters of
  the alphabet between them. A definition ends where the next entry of the book starts, also when that
  entry has no full stop after its pronunciation.
- Only `definition_kin` changes. The 1,356 entries, their order, `entry_id`, `source_page` and all other
  fields stay equal, byte by byte. Entry IDs are public addresses: they never move.
- The text is the text of the book. Do not write, complete, translate or correct a word. When the book
  itself has no full stop at the end, the definition has none.
- A check that runs in CI without the book: no definition ends with a headword and a pronunciation, and
  the definitions without a full stop at the end are a short list of known entries, each one checked
  against the book.
- A list of all changed definitions in the outcome: the entry, the kind of fault, the last words before
  and after.
- The recorded answers and examples that show a changed definition are made again, by their own commands.

## Not in this ticket

- **Entries that the parser lost.** The book has about 1,620 entries and the dictionary 1,356. Terms like
  "Chatbot", "Intranet" and "Cloud computing" are not on the site. The new parser sees them, so it reports
  their number and their list in `pipeline/build/`, but it does not add them. The owner decides.
- Wrong headwords (some entries have an English or French text as headword).

## Done when

- [ ] Each changed definition is a piece of the book text, from the `SH:` of its entry to the start of the next
      entry (a check over all 1,356 entries, not only the changed ones)
- [ ] All fields other than `definition_kin` are equal to before (a check against the old file)
- [ ] The parser has tests for: a page end in a sentence, a page end after a full stop, an entry without the
      full stop, a letter of the alphabet and a page number between two parts, a definition with brackets
- [ ] The search results and their order are the same as before
- [ ] The list of the changed definitions and of the remaining ones without a full stop is in the outcome
- [ ] The new data is on the preview and on the live site
