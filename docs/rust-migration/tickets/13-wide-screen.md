---
type: Ticket
title: "13 — The page is centred on a big screen"
description: On a screen wider than 1440 px, the header, the side column, the results and the entry column stay together in the middle, at most 1440 px wide.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["12"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T16:47:42+09:00" }
---

# 13 — The page is centred on a big screen

Part of [the map](../map.md). The owner asked for it on 2026-12-23, with a picture of the search page at
2560 px: the side column is at the left edge, the text-size buttons are at the right edge, and most of
the page is empty.

## Decisions

- **At most 1440 px of the screen, in the middle,** for the content of the header and for all pages with a
  side column (search, contact, API pages). The width counts in pixels of the screen at each text size:
  `calc(1440px / var(--zoom))`, one token. So a bigger screen shows exactly the layout of a 1440 px
  screen, with white at both sides.
- **The green goes over the full width,** as today (header and search band).
- **The edges align:** on a wide page the logo starts at the same line as the text of the side column, and
  "Get API Key" ends at the same line as the text-size buttons.
- Nothing changes at 1440 px and below, except this alignment in the header.

## Done when

- [x] A browser test at 1920 and 2560 px, at A, A+ and A++: the content is at most 1440 px wide and in the
      middle (with and without the entry column), the edges align, and there is no sideways scroll
- [x] The columns still stick below the header
- [x] The narrow pages (entry, about, sign-in) stay in the middle, as today

## Outcome

Built on the branch `fix/wide-screen` (2026-12-23).

- One token in `base.css`: `--frame: calc(1440px / var(--zoom))`. The rules themselves use it, with no
  override: `.site-header-inner` (was `90rem`), `.with-sidebar` (search and contact) and `.docs` (API
  pages) are at most `--frame` wide, with `margin-inline: auto`. The search band keeps its 64rem.
- The header padding is 20px from 36rem (was 24px, and 32px from 62rem): the padding of the side column
  and of the results. So the logo starts at the line of the side text, and "Get API Key" ends at the line
  of the text-size buttons. At 1440 px and below this is the only change.
- New test `tests/browser/frame.test.mjs` (12 tests: 1920 and 2560 px × A, A+, A++): header and page at
  most 1440 px of the screen and in the middle, with and without the entry column; the column ends at
  the frame; the green header and band are full width; the logo and "Get API Key" align; the side
  column and the entry column stick below the header; contact and two API pages in the middle; entry,
  about and sign-in pages in the middle; no sideways scroll.
- Gate: every line 0 (70 browser tests). `PAGES.md` describes the widths.
- Live since 2026-12-23 16:45 (Asia/Tokyo), version `e63adec9`. On the live site at 1920 and 2560 px, the
  page is 1440 px wide with the same space on both sides. The smoke test passed (49 of 49).
- Three checks of the review failed first, because other programs on the same computer used the port of the
  tests (8791). On separate ports the same commit passed them all. Give each worktree its own ports.
