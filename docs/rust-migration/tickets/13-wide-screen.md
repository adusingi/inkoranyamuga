---
type: Ticket
title: "13 — The page is centred on a big screen"
description: On a screen wider than 1440 px, the header, the side column, the results and the entry column stay together in the middle, at most 1440 px wide.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["12"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T16:18:52+09:00" }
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

- [ ] A browser test at 1920 and 2560 px, at A, A+ and A++: the content is at most 1440 px wide and in the
      middle (with and without the entry column), the edges align, and there is no sideways scroll
- [ ] The columns still stick below the header
- [ ] The narrow pages (entry, about, sign-in) stay in the middle, as today
