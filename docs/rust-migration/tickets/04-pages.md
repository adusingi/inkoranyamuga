---
type: Ticket
title: "04 — Web pages in Rust"
description: Server-rendered pages with the same look, nine themes and a small script.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["02"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T13:17:29+09:00" }
---

# 04 — Web pages in Rust

Part of [the map](../map.md).

## Scope

- askama templates for `/`, `/entry/{id}`, `/about`, `/contact`, `/api-docs` and its reference pages, `/get-api-key`, the 404 and error pages. The forms work in ticket 05.
- Same look as today: nine themes, stored in `localStorage` under the same key, font sizes, Cormorant Garamond and Inconsolata served by the Worker itself.
- Search works without JavaScript. With JavaScript, results change while the user types, as today (pause of 250 ms). A newer answer is never replaced by an older one. The browser address follows the search, so a result can be shared.
- The API pages describe `/api/v1`, MCP and UTCP, and keep the legacy routes. The numbers come from the code, not from hand-written text.
- Security headers and a strict content security policy with no inline script except by nonce. Page titles, descriptions, `sitemap.xml` and `robots.txt`.

## Done when

- [x] Screenshots of each page at 390, 768 and 1440 pixels, old and new side by side, in the default theme and one light theme; each visible difference is fixed or listed with its reason
- [x] Keyboard use and contrast are checked
- [x] Search with JavaScript off works

## Outcome

Built in `crates/ink-worker` (`src/pages/`, `templates/`, `public/`);
[PAGES.md](../../../crates/ink-worker/PAGES.md) describes it and lists
every difference from the Next.js pages with its reason.

- **Pages:** all pages of the scope, plus `/results` (the results part
  for the script), `sitemap.xml` (every entry) and `robots.txt`. Titles,
  descriptions, canonical links. 500 page when the index does not load.
- **Look:** same layout on every page. Compared in Chromium at 390, 768
  and 1440 px in mobayilo and catppuccin latte, against the Next.js app
  (local, same data) on 16 pages: entry and 404 0.0–0.1 % of pixels, home
  and search 0.4–1.2 % (contrast changes); the other pages differ by
  their new content. `/get-api-key` was compared against the live site
  (6 page loads), because the local app cannot draw the signed-out page.
- **Fixed old faults:** header overflow at 640–1090 px, a wrapping submit
  button, contrast in eight themes, status colours, the focus border of
  latte fields, focus ring and skip link, no API menu below 1024 px, the
  wrong theme name in the footer, an invalid overlay tint, `color-scheme`.
- **Search:** without JavaScript a GET form with links; with it, a
  250 ms pause, abort and newest-answer check, `replaceState`, no lost
  keystrokes, count in a live region.
- **Security:** a CSP without `unsafe-inline` and without inline code
  (no nonce needed); theme set by a blocking external script, so no
  flash.
- **Fonts:** the two woff2 subsets of the old build with their OFL
  licences; they have every character of the dictionary.

### Checks

- `cargo fmt --check`; clippy native (workspace, all targets) and wasm32
  with `-D warnings`; `cargo test --workspace`: 100 passed, 0 failed
  (`ink-worker`: 37 unit tests and 9 in `tests/pages.rs`, among them escaping, CSP
  on 21 pages and WCAG contrast of every theme).
- `npm run test:browser` (Chromium, Playwright 1.66.1): 13 passed. The
  search tests fail with the pause at 0 or without the abort; the theme
  tests fail without `start.js` or without the restore on Escape; the
  contrast test fails with an old colour back.
- `E2E_PORT=8792 E2E_INSPECTOR_PORT=9232 bash scripts/e2e.sh`: 74 of 74,
  after the merge of ticket 09.

### Deviations

- Ten themes, not nine: the app has ten (`src/lib/themes.ts`).
- The shapes of `/api/v1` and its `translate` parameter (`term`) in the
  API pages are assumed from the plan; ticket 03 must confirm them.
  `src/pages/facts.rs` repeats the limits of ticket 03 until its
  constants exist.
- `e2e.sh` takes `E2E_INSPECTOR_PORT` (default 9229 as before).
- New dev dependency `playwright` in `crates/ink-worker`; the browser
  tests are not in CI.
