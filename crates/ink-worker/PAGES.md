---
type: Reference
title: ink-worker web pages
description: How the Worker draws the web pages of Inkoranyamuga in Rust (askama, static assets, search with and without JavaScript, the Entry ID and its copy button, the correction page of an entry, themes, fonts, security headers) and every place where they differ from the pages of the old app (tag nextjs-final), with the reason.
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T10:40:13+09:00" }
---

# ink-worker web pages

The Worker draws the pages of the old app (tag `nextjs-final`) with the same look:

| Path | Page | Cache |
| --- | --- | --- |
| `/` with `q`, `letter`, `domain`, `page` | Search and browse | `public, max-age=300` |
| `/results?…` | The results part of `/`, for the script (`noindex`) | `public, max-age=300` |
| `/entry/{id}` | One entry | `public, max-age=300` |
| `/about`, `/api-docs`, `/api-docs/reference/{page}` | Text pages | `public, max-age=300` |
| `/contact`, `/get-api-key`, `/sign-in/…` | Forms that post without JavaScript ([ACCOUNTS.md](ACCOUNTS.md)) | `no-store` |
| `/entry/{id}/suggest` | The correction form of one entry (`noindex`, not in the sitemap; below) | `no-store` |
| `/sitemap.xml`, `/robots.txt` | Every page and entry; `/results` is disallowed | `public, max-age=300` |
| Other paths outside `/api` | The 404 page | `no-store` |

The agent paths (`/mcp`, `/utcp`, `/.well-known/agent-card.json`,
`/llms.txt`, `/api/v1/…`) are never pages, for every method: the agent
surface answers them (`tests/routing.rs`).

If the dictionary does not load, a page that needs it is the 500 page
(`no-store`, with a "Try again" link); the sign-in pages, `/robots.txt`
and the 404 page still work. A method that a page does not take gets 405
("This address does not answer this request method.") with its `allow`
header (`GET, HEAD`; `GET, HEAD, POST` for the forms).

**Origin.** Canonical links, the sitemap, the examples of the API pages
and the sign-in link take the origin only from `PUBLIC_ORIGIN`, never
from the request URL or `Host`. Without a valid value every page is the
500 page and the log names the variable.

**Limit (decision N2).** One client (`CF-Connecting-IP`) may make 300
requests a minute to the pages and the APIs together (binding
`RATE_LIMIT_SITE`, the outer level of the agent surface). The check
comes before the dictionary load. Over the limit, a page is the HTML 429
page with the same security headers, `no-store` and `Retry-After`;
`/results` keeps the status 429, so the search script shows its message.
Static files are served before the Worker and do not count
(`tests/page_limit.rs`; `scripts/e2e_agent.py` against `wrangler dev`).

## Code

- `src/pages/mod.rs` routes a path to a `Page`; `render.rs` and
  `doc_render.rs` give its template, status and headers.
- `src/pages/view.rs` is the only page module that reads `ink_core`
  types; the templates get plain views.
- The API pages take every fact from the code that enforces it:
  `facts.rs` reads the rate-limit levels (`caller.rs`), `ink_tools::Limits`
  and the page sizes of `ink_core`; `endpoints.rs` and `prose.rs` take
  paths, parameters, descriptions, tool names and the MCP name from
  `ink_tools::REGISTRY`; `answers.rs` makes every `/api/v1` example
  answer (successes, errors, 429 with `Retry-After`) with
  `Registry::handle`; `legacy_prose.rs` takes the legacy bodies from
  `auth.rs`. `tests/docs_registry.rs` fails when a page names a `/api/v1`
  path or a parameter that the registry does not have.
- `templates/` are askama templates. Data is escaped by askama; no
  template uses `|safe`. `tests/pages.rs` loads an index with `<script>`
  and quotes in every field and checks the output.
- `public/` is served by Workers static assets. Each URL has
  `?v=<FNV-1a hash of the file>` (computed at compile time in
  `src/pages/assets.rs`), and `public/_headers` gives `/assets/*` one
  year of `immutable` cache.

## Security headers

Every page sends `content-security-policy: default-src 'none';
script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';
connect-src 'self'; form-action 'self'; base-uri 'none';
frame-ancestors 'none'`. No page has an inline script, style attribute
or event attribute, so no nonce is needed (`tests/pages.rs` checks 21
pages; `tests/browser/chrome.test.mjs` checks that Chromium reports no
violation). Also: `x-content-type-options: nosniff`,
`referrer-policy: strict-origin-when-cross-origin` (`strict-origin` on the
sign-in pages, which can hold a link token: [ACCOUNTS.md](ACCOUNTS.md)),
`x-frame-options: DENY`, `cross-origin-opener-policy: same-origin`,
`permissions-policy`, `strict-transport-security` (one year, with
subdomains).

## Search

- **Order**: the entries that have exactly the typed text as headword,
  synonym, English term or French term come first, then the other results
  by similarity (`ink_core::Order::ExactFirst`, ticket 11). `/` and
  `/results` give this order; the JSON routes `/api/internal/terms` and
  `/api/terms` keep the order of the old app.
- **With JavaScript** (`public/assets/js/search.js`): a search starts
  250 ms after the last keystroke; a letter, a page, a domain or Enter
  starts it at once. A new search aborts the old request, and only the
  newest answer is shown. The script never writes the field while the user
  types. The address follows with `history.replaceState`. The result line
  is `role="status"`, so screen readers hear the count.
- **When the newest search fails** (network error, or any status that is
  not 2xx): the results of the earlier search go, the result line says
  "Too many requests. Wait a moment, then try again." (429) or "The
  search failed. Check your connection, then try again.", in `--bad`, and
  a "Try again" button repeats the search (focus goes to the search
  field). An aborted search, or the failure of a search that is not the
  newest, shows nothing. The next answer removes the message.
- **A page after the last** (any `page=` in the address): the text says
  "No terms on this page. The last page is N.", "prev" goes to page N
  and the label is "– / N". The JSON routes keep their answer.
- **Without JavaScript**: the search is a GET form (`/?q=…`) with a
  Search button; letters and pages are links; the domain list has an
  Apply button. The form also sends an empty `domain=`, which the server
  ignores.

`tests/browser/search.test.mjs` tests each rule in Chromium; with the
pause set to 0 or without the abort and the newest check, its tests fail.
`tests/browser/search-errors.test.mjs` tests 429, a network failure, a
silent failure of an older search and the retry by keyboard; three of its
four tests fail with the old script (the silent one passed already, as
the old script was always silent).

## Entry ID

Each `/entry/{id}` page shows the Entry ID (`rcha-it-000001`) as the
first fact row, "Entry ID", in the main text colour, because a reader
names it when they write about the entry. The id is a plain text span with `user-select: all`, so
one click selects all of it. Next to it is a copy button (icon and
"Copy", accessible name "Copy Entry ID", 44 by 44 px). The label stands
on the baseline of the id; below 376 px of width the button goes under the
id.

## Correction of an entry

Directly below the facts of `/entry/{id}`, one link, "Suggest a
correction" (44 px high, no script), opens `/entry/{id}/suggest`. That
page shows the headword, the id, English, Français and the definition
(a definition of more than 240 characters is in a `<details>`: its first
120 characters, then "Show the whole definition"), then the field "What should change?"
(with `autofocus`), the optional email field and "Send". At 390 by 844 px
the field and "Send" are in view without a scroll for a usual entry. The
form posts without JavaScript; a refused send shows the page again with
the typed text, a plain text above the form, focus on it or on the field
to correct, and a new stamp. After the send: "Thank you" and a link back
to the entry. The rules of the send are those of `/contact`
([ACCOUNTS.md](ACCOUNTS.md), "Message forms"). The fastest path, from the
first click on the entry page to "Thank you", took 3.27–3.35 s in Chromium; the
stamp needs 3 s (`tests/browser/suggest.test.mjs`).

**Copy buttons** (`public/assets/js/ui.js`, the same code for the key
page, the endpoint URL and the code tabs): a click writes
`data-copy-text` to the clipboard. On success the label
(`[data-copy-label]`, else the whole button) shows `data-copy-done`
("Copied"; "✓" when not set) for 1.8 s, and the live region named by
`data-copy-status` (`role="status"`) says it. When there is no clipboard
or the write fails, the element named by `data-copy-select` is selected,
so that the visitor can copy it by hand, and the live region says "Not
copied. The text is selected: copy it by hand." A second click during
the 1.8 s restarts the time and keeps the first label. Without
JavaScript every `.code-copy` is hidden, so there is no dead button.

`tests/entry_page.rs` checks the row, the exact id, the button and the
escaping; `tests/browser/entry-id.test.mjs` checks copy by Enter and
Space, "Copied" and the live region, the fallback (refused write and no
clipboard), no button without script, the layout at 320, 390 and
1440 px, and no horizontal scroll at 320 px.

## Themes and text size

`public/assets/js/start.js` is a blocking script in `<head>`, before the
style sheets. It reads the theme and the text size from `localStorage`
(only known values) and sets them on `<html>` before the body exists, so
the default theme never flashes (tested in Chromium). The switcher is a
native `<dialog>`: `/` opens it (not in a field), arrows preview, Enter
applies, Escape or a click outside restores. Without JavaScript the theme
and text-size buttons are hidden.

## Fonts

`public/assets/fonts/` has the two files that the build of the old app served:
the Google Fonts "latin" subsets of Cormorant Garamond (v4.001) and
Inconsolata (v3.001), variable woff2, each with its SIL Open Font License
1.1 (from the `google/fonts` repository; no Reserved Font Name). Both have
â, î, û and ’, and every character of `data/dictionary.json`
(checked with fontTools). Fallback faces with metric overrides keep the
layout while the fonts load.

## Differences from the pages of the old app

Compared in Chromium at 390, 768 and 1440 px, in mobayilo and catppuccin
latte, with the same data. Same layout on every page; these are the
differences.

**Fixed faults of the old pages**

| Fault | Fix |
| --- | --- |
| The header overflowed by 5 px at 640 px and wrapped "Get API Key" on three lines from 768 to about 1090 px. | The language pills show from 1152 px; the button does not wrap. |
| "Send message" wrapped on two lines at 390 px and touched its note. | The button is "Send", 44 px high; 12 px gap. |
| Text colours below WCAG AA (4.5:1) in eight of the ten themes (list below). | Raised to 4.6:1 with the smallest change. |
| Status codes `#ef4444` were 2.3–3.9:1 on dark panels; the light green was 4.1–4.4:1. | `--bad` `#f87171` (nord `#fca5a5`, `--ok` `#4ade80`); light `--ok` `#166534`. |
| The focus border of fields in catppuccin latte was 2.8:1. | `--line-strong` `#6c80f0` (3.1:1, WCAG 1.4.11). |
| Focus was the browser default, hard to see in several themes; no skip link. | A 2 px accent ring; fields keep their border; "Skip to content" link. |
| Below 1024 px the API pages had no menu. | A menu (`<details>`) above the page. |
| The footer theme button named mobayilo in every theme. | It names the current theme. |
| The overlay tint used `rgba(var(--background-rgb), 0.72)` with a space-separated value, which is not valid CSS, so only the blur applied. | `rgb(var(--background-rgb) / 0.72)`. |
| Native controls and scroll bars were light in dark themes. | `color-scheme` per theme. |
| The textarea hint was 12 px below the field, the input hints 6 px. | 6 px for all. |
| Below 768 px the header had no link to "Get API Key" or "Contact". | The header keeps "Get API Key" on a phone; the footer links to Contact (`tests/browser/account.test.mjs`). |

`src/pages/contrast.rs` checks every text colour on its grounds (4.5:1)
and the focus border (3:1) in every theme; with any old value back, it
fails.

**Contrast changes** (old → new)

| Theme | Changes |
| --- | --- |
| mobayilo | muted-soft `#64748B` → `#8693a5` |
| vesper | muted-soft `#69708b` → `#82889f` |
| tokyo night | muted-soft `#7982a9` → `#8c94b5` |
| nord | muted-soft `#81a1c1` → `#abc0d5`; accent-strong `#8fbcbb` → `#97c1c0` |
| osaka jade | muted-soft `#53685b` → `#93a098`; accent `#509475` → `#559779` |
| catppuccin latte | muted-soft `#8c8fa1` → `#656774`; accent `#7287fd` → `#5665be`; accent-strong `#8839ef` → `#8036e1`; chip-foreground `#8839ef` → `#7d34dc`; line-strong `#7287fd` → `#6c80f0` |
| solarized light | foreground `#586e75` → `#546a70`; muted `#657b83` → `#576a71`; muted-soft `#93a1a1` → `#606969`; accent `#268bd2` → `#2073ae`; accent-strong `#2aa198` → `#1e726c`; chip-foreground `#268bd2` → `#1d6ba2` |
| rose pine dawn | muted `#6e6a86` → `#68657f`; muted-soft `#9893a5` → `#6a6773`; accent `#907aa9` → `#79668e`; accent-strong `#d7827e` → `#8e5653`; chip-foreground `#907aa9` → `#726086` |

**Changed content**

- The API pages describe `/api/v1` (no key needed to start; 30 or 120
  requests per minute; 20 or 100 results), MCP and UTCP (new page
  "MCP and UTCP"), the legacy routes (new page "Legacy Routes") and
  `GET /api/v1/translate` (new page "Translate Term"). The numbers come
  from `src/pages/facts.rs`. The old addresses stay.
- After the merge with ticket 03, the API pages were checked against the
  real answers and corrected: the path parameter is `{id}`, not
  `{entry_id}`; a list is `results` with `max_limit`, not `data`; a
  translation is `{term, matches, note}` and the domains are
  `{domains: […]}`, not arrays; `q` is optional; only List Terms takes
  `page` and `limit`; `X-API-Key` and `bearer` in any case work on
  `/api/v1`; a missing key is never a 401 there, a key that is not valid
  is (with `WWW-Authenticate`); each endpoint lists only the statuses
  that it can give (400, 404, 405, 413, 503 were missing or wrong); the
  site limit of 300 and `Retry-After` are named; the MCP client
  configuration shows the key header.
- The Errors page shows the real error bodies; the old "schema" box
  named fields (`docs`, `retry_after` on every error) that not every body
  has.
- `/get-api-key`: "Sign in with your email address" (a 6-digit code and
  a link), then the key list with make and revoke on the same page; the
  old app emailed nothing but needed an outside sign-in service.
- `/contact` posts as a plain form: errors and the success text come from
  the server, focus goes to the first error, and the typed values stay
  after a refused or failed send. It has two fields (the message and an
  optional email); the name, the email that was required and the hidden
  `purpose` are gone (a key rotation request is
  `/contact?mode=api-key-rotation`); a correction starts on the page of
  the entry.
- `/about` lists the `/api/v1` routes and the limits.
- The search field, selects and buttons inherit their font size, as in
  the old app (its `font: inherit` rule beat the Tailwind sizes); this is
  copied on purpose.
