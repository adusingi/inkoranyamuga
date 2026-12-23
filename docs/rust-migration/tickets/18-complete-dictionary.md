---
type: Ticket
title: "18 — Every entry of the book, with its main term"
description: The dictionary gets the about 265 entries that the old parser lost, and about 210 entries show the main term of the book first and keep the synonym as a synonym.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["17"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T22:30:54+09:00" }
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

- [ ] Each entry of the book is in the data once, or on the short list with its reason
- [ ] The 1,356 Entry IDs and the domain IDs give the same entry and domain as before (a check)
- [ ] "Amakuru", "Aderesi" and "Agashusho nyobora" are headwords, and "Imbonwa", "Indanga" and "Agashusho
      ndanga" are their synonyms; "chatbot", "intranet", "cloud computing" and "digital economy" have an entry
- [ ] The old headword of each of the 1,356 entries finds its entry on every route (a test over all of them)
- [ ] `check_translation` gives `used` for "data" with "amakuru" and with "imbonwa"
- [ ] The comparison with PostgreSQL passes unchanged on its own copy of the old data
- [ ] The Worker that is live now reads the new seed (a test, or a safe order of the release)
- [ ] Size of the seed and of the Wasm, and the local CPU of a first search, before and after
- [ ] The new data is on the preview and on the live site
