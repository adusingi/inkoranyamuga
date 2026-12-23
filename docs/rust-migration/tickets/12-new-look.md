---
type: Ticket
title: "12 — A new look: green and white, with the entry on the right"
description: One look in green and white for the whole site, a larger text font, a large search bar in the header colour, and the entry next to the results on a wide screen.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["11"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T16:12:09+09:00" }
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

- [x] All pages have the new look at 320, 390, 820, 1100 and 1440 px, at A, A+ and A++, with no sideways
      scroll and no cut or covered text
- [x] The search and an entry work with the keyboard only, and without JavaScript
- [x] Browser tests for the column: open, change, close, Escape, focus, a failed load, a modifier key, a
      new search, a narrow screen
- [x] Contrast is checked for both colour sets
- [x] No theme code, no colour of the old site and no gradient is left (a test looks for them)
- [x] The font files and their licences are in the repository, and no page loads a file of another host
- [x] CPU of the first page request before and after, in the outcome

## Outcome

**Live since 2026-12-23, 16:10 (Asia/Tokyo)**, version `6ce495e1`. On the live site the smoke test (49
checks), the check of the correction page and a check of the new look at 390 and 1440 px pass. For about
one minute after the deploy, some answers still came from the old version. Such a page asked for
`themes.css`, which is gone, so it had no colours until the next load. A later release that removes a
style sheet can keep the old file for one release to prevent this.

Built on the branch `feat/new-look` (2026-12-23).

**What changed**

- One look: `public/assets/css/tokens.css` (was `themes.css`) has the two sets of the CTO: the page
  (`:root`, `.on-page`) and the green band (`.band`: the header and the search area). No other sheet
  names a colour. The ten themes, their dialog, their button, the "/" key and `themes.rs` are gone; a
  stored theme does nothing.
- The old sheets were changed in place; rules that nothing uses were removed. `search.css` was split
  (the band is `band.css`) to stay under 300 lines. `--font-mono` is now `--font-text`; code has
  `--font-code`. One radius token for the round shapes, `--radius-button`.
- Fonts: Atkinson Hyperlegible Next v2.001 (`atkinson-hyperlegible-next-latin-v2001.woff2`, weights
  200–800) with its OFL text. It has all 100 characters of `data/dictionary.json` (fontTools). Its
  fallback face on Arial has metric overrides (ascent 99.55%, descent 31.97%, size 98.85%). Only the
  text and the display fonts are preloaded; Inconsolata is for code only.
- Text size: `html { zoom }`, A+ by default (`data-font-size="large"` from the server). The layout uses
  container queries; the sticky columns are `calc(100vh / var(--zoom) - var(--header))` high.
- Search page: the band with the search bar and seven words to try (each has an exact entry: a test),
  the letters and the domain on the left, the results, and the column of the entry on the right. The
  column uses `templates/partials/entry.html`, the same part as `/entry/{id}`; its title is an h2, and
  ids stay single. The copy button works by one delegated listener. The mark of the typed text is in
  Rust (`src/pages/mark.rs`): parts that askama escapes, no case, quotes folded, never a cut inside a
  character. On a phone the domain and the letters outside the form have the `form` attribute.
- The favicon is the logo on the green (`scripts/favicon.mjs` draws it). The mail accent is `2e6b3a`.
- The clear button of the search field is an own icon in the page colours (`clear-v1.svg`), as Chromium
  draws a fixed blue cross.

**Tests removed** (they tested the themes, which are gone)

- `themes.rs`: `every_theme_has_its_colours_and_its_label_rule`,
  `the_start_script_knows_the_key_and_every_theme`.
- `contrast.rs`: `every_theme_meets_wcag_aa` (replaced by `both_colour_sets_meet_wcag_aa`).
- `chrome.test.mjs`: "the stored theme is set before the body exists (no flash)", "a stored theme that
  does not exist is ignored", "the theme switcher works by keyboard", "\"/\" types a slash in a field
  and does not open the switcher".
- Moved, not removed: `cards_cut_long_lists_and_names` (from `home.rs` to `cards.rs`). The tests that
  ran in two themes (`account.test.mjs`, `suggest.test.mjs`) now run at A+ and A++.

**Tests added**

- Rust: `mark.rs` 5, `cards.rs` 1 more, `home.rs` `every_word_to_try_has_an_exact_entry`, `contrast.rs`
  `both_colour_sets_meet_wcag_aa` and `the_search_field_in_the_band_takes_the_page_colours_again`,
  `tests/look.rs` 2 (no theme code, no old colour, no gradient; only `tokens.css` names colours),
  `tests/pages.rs` the escape of a marked part.
- Chromium: `pane.test.mjs` 10 (open, change, Close and Escape with focus, copy, failed load, modifier
  key, new search, narrow page and Back, Back from elsewhere, sticky columns at three sizes);
  `search.test.mjs` 3 (the form on a phone without JavaScript, the words to try, one request for
  each click on a word to try: it failed with the handlers that `sync()` added again at each search); `chrome.test.mjs` 2
  (the stored size before the body; A+ without JavaScript).
- Changed to keep their intent at a zoomed size: the measures of the Entry ID, the focus ring and the
  target of "Suggest a correction" are in CSS pixels; the target is measured in the window. The
  Entry ID test checks the smaller Copy button (32 px high, a target above 24 px) and that it goes
  below the id only when the two do not fit on one row.

**Contrast.** No value of the CTO needed a correction (blue first, then green). The smallest ratios:
`--muted-soft` on the band 5.32:1 and on `--wash` 5.43:1; white on `--accent` 6.4:1. Two additions:
`--line-field` `#7d877f` for the borders of fields (3.27:1 on `--wash`), and neutral `--panel`
`#f4f6f4` and `--line` `#d8dfd9` instead of the blue-grey ones, as the CTO allowed.

**CPU** (`scripts/cpu.sh`, local `wrangler dev`, base `55cab5e` and this branch in turns, 10 turns;
median, with the range):

| Request | Before | After |
| --- | --- | --- |
| First request of an isolate, a page (`/?q=computer`), 20 each | 5.56 ms (5.24–10.05) | 5.85 ms (5.15–7.68) |
| First request of an isolate, the API, 20 each | 5.69 ms (5.07–7.64) | 5.94 ms (4.26–7.00) |
| Warm `/`, 40 each | 0.51 ms | 0.56 ms |
| Warm `/entry/rcha-it-000988`, 40 each | 0.40 ms | 0.40 ms |

The API code did not change and moved by the same +0.25 ms, so the difference is in the noise of the
local measure. The pages are smaller: `/?q=computer` 26,318 → 23,115 bytes, an entry 12,271 → 7,098.

**Checks.** The gate: every line 0 (257 Rust tests, 74 + 81 e2e checks, 145 account checks, 58
browser tests). A sweep of every page at 320, 390, 820, 1100 and 1440 px at A, A+ and A++ (225
pictures) found no sideways scroll and no script error.

**Deviations**

- "Suggest a correction" is 36 px high, as asked, with a 44 px target (an invisible edge above and
  below). The Copy button of the Entry ID is 32 px high (CTO review), no longer 44 px.
- After the CTO review: the text-size buttons stay on the row of the result line on a phone, the
  placeholder is "Search a word" (the label keeps the long text), "required" is plain text.
- The wide layout needs a window of 64rem and a page of 56rem at the text size: at 1100 px with A++
  the entry opens as a page.
- The pager says "Previous" and "Next"; the domain of a result is plain green text.
- On the correction page at 390 px the note "Sent to the maintainers for review" stands beside "Send",
  and the gaps are smaller, so that the field and "Send" stay on the first screen at A+.
- The mail is white with the green accent, like the site.
- `docs/TASKS.md` names the themes only as the history of the old app; it was not changed.
