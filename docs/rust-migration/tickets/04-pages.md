---
type: Ticket
title: "04 — Web pages in Rust"
description: Server-rendered pages with the same look, ten themes and a small script.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["02"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T13:30:09+09:00" }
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

### After the CTO review

- **Failed live search:** when the newest search fails (network, or a
  status that is not 2xx), the old results go; the live region says why
  (429: too many requests, wait a moment) and a "Try again" button repeats
  it. Aborted or older searches stay silent. Four browser tests; three
  fail with the old script. Checked at 390 and 1440 px in mobayilo and
  catppuccin latte; the colours (`--bad`, `--muted`) are in the contrast
  test.
- **Page after the last:** "prev" goes to the last page, the label is
  "– / N", the text names the last page. Web pages only; JSON routes and
  `ink-core` unchanged. Unit test with a page of 20 digits and with a
  page 3 of a one-page letter.
- **`scripts/cpu.sh`:** 10 rounds by default (58 s); odd rounds measure
  the API first request, even rounds `/?q=computer`; every round measures
  warm API routes, `/`, an entry, an API reference page and
  `/sitemap.xml`. First request: API 5.13–5.35 ms, page 5.20–5.74 ms;
  warm pages 0.20–0.66 ms, `sitemap.xml` 0.59–1.88 ms (9 of 10 at most
  1.06 ms). The module is now 801,554 B (272,442 B gzip); the README also
  corrects the size limit (64 MiB uncompressed, read on 2026-12-22).
- **Checks:** fmt; clippy native and wasm32; `cargo test --workspace`
  101 passed; `cargo audit` with the allowed warning only; e2e 74 of 74;
  browser tests 17 of 17.

### CTO review

All checks run again: formatting, clippy native and wasm32, audit, documentation, 101 tests, end-to-end 74 of 74, browser tests 17 of 17, Next.js lint and types. Own screenshots of nine pages at three widths in two themes: no overflow. The first review found a failed search that kept the old results, and a pager that led nowhere after the last page; both are fixed. Ten rounds of `scripts/cpu.sh`: first request 5.28 to 5.41 ms on the API and 5.35 to 6.16 ms on a page; warm pages 0.20 to 0.67 ms, `/sitemap.xml` up to 1.31 ms (local numbers).

After ticket 03 is merged: take the limits from its constants, and make the API pages agree with the real `/api/v1` answers. The browser tests go into CI in ticket 06.
