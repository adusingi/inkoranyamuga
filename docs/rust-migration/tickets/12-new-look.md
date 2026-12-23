---
type: Ticket
title: "12 — A new look: green and white, with the entry on the right"
description: One look in green and white for the whole site, a larger text font, a large search bar in the header colour, and the entry next to the results on a wide screen.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["11"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T14:38:23+09:00" }
---

# 12 — A new look: green and white, with the entry on the right

Part of [the map](../map.md).

## Why

The owner compared several designs on 2026-12-23 and chose the page of today, improved. The text was
too small, the page looked like a tool for programmers, and a reader had to leave the results to read
an entry.

## Decisions of the owner

- **Two colours:** the green of the hills of Rwanda, `#2e6b3a`, and white. No gradient. The text is dark
  on white. (Blue `#0057ff` was tried first.) The bright green of the old site goes.
- **The header is green** and says "Inkoranyamuga - IT". The rest of the page is white.
- **The title block of the search page goes** (title and the "Unofficial, searchable edition" text).
  The text-size buttons stay.
- **Search:** one large white bar with a "Search" button inside, and words to click below it.
- **The entry opens on the right** when a word is selected.
- **No decoration.** An imigongo border was tried and dropped.
- **Text size A+ is the default.**
- **Font: Atkinson Hyperlegible Next** (SIL Open Font License 1.1), served by this site, never from a
  link to another host.

### Added by the owner on the same day: less design

- "1,356 terms" is only bold text: no background.
- The title of a result has no underline when the pointer is on it.
- The column on the right has the same background as the selected result.
- "Suggest a correction" is a smaller button: green background, white text.
- The domain of an entry is plain text: no background and no border.
- "Get API Key" in the header is white with green text.
- The search bar and the buttons are fully round (`border-radius: 999px`, one token). The letters in the
  side column, the text-size buttons and the fields of the forms keep their small corners.

## Decisions of the CTO

- **A fill or a border is only for what a reader can click or type in**, or for the selected result and
  its column. Thus the language labels in the header are plain text too. The domain is always on its
  own line in a result. A keyboard focus stays clearly visible everywhere.
- On a narrow screen the entry page is white; the coloured column is for a wide screen only.

- **One look.** The ten themes, their button, their dialog and the "/" key go: they do not agree with
  two colours. A stored theme in the browser does nothing.
- **The colours are tokens** in one place, one set for the white page and one for the green band. Text
  reaches 4.5:1 and borders of fields 3:1 (`src/pages/contrast.rs` keeps the check, for both sets).
- **Fonts:** Cormorant Garamond stays for headwords and titles. Inconsolata stays only for code on the
  API pages, and is not preloaded.
- **The words below the search bar say "Try:"**, not "Popular searches": the site does not record
  searches. They are links (`/?q=…`), and each one has an exact entry (a test).
- **The search band is on the search page only.** The search works without JavaScript, as today.
- **Text-size buttons:** right of the result line ("6 entries for …"). The server sends A+
  (`data-font-size="large"`), so it is also the size without JavaScript. A stored choice wins.
- **Results:** headword, English terms, French terms, domain. The typed text is marked (bold, green) in
  the headword and the terms; the server makes the mark, escaped.
- **The entry on the right** is for a wide screen (from 64rem) with JavaScript:
  - The link of a result stays `/entry/{id}`. A plain click loads that page and shows its entry part
    in the column; no new route. A click with a modifier key opens the page as always.
  - If the load fails, the browser goes to the entry page.
  - The selected result is marked (`aria-current`). The focus goes to the headword in the column.
    "Close" and Escape close it and give the focus back to the result.
  - "Suggest a correction" and the copy button of the Entry ID work in the column.
  - A new search closes the column.
- **On a narrow screen** a result opens the entry page. "Back" there returns to the results with the
  search, when the reader came from them.
- **On a phone** the letters are one row that scrolls sideways, and the header has "Get API Key".
- The emails, the favicon and the logo use the new green too.

## Rules that stay

- The content security policy does not change: no inline script or style, nothing from another host.
- The page of an entry keeps its address, its cache rules and its text for search engines.
- The footer keeps "Data published by Rwanda Cultural Heritage Academy (2026). Independent project,
  not affiliated with RCHA."
- The legacy routes, `/api/v1`, MCP and D1 do not change.
- The first request of an isolate must not become measurably slower.

## Done when

- [ ] All pages have the new look at 320, 390, 820, 1100 and 1440 px, at A, A+ and A++, with no sideways
      scroll and no cut or covered text
- [ ] The search and an entry work with the keyboard only, and without JavaScript
- [ ] Browser tests for the column: open, change, close, Escape, focus, a failed load, a modifier key, a
      new search, a narrow screen
- [ ] Contrast is checked for both colour sets
- [ ] No theme code, no colour of the old site and no gradient is left (a test looks for them)
- [ ] The font files and their licences are in the repository, and no page loads a file of another host
- [ ] CPU of the first page request before and after, in the outcome
