---
type: Reference
title: ink-worker web pages
description: How the Worker draws the web pages of Inkoranyamuga in Rust (askama, static assets, search with and without JavaScript, the guide and its tested commands, the Entry ID and its copy button, the correction page of an entry, the look, fonts, security headers) and every place where they differ from the pages of the old app (tag nextjs-final), with the reason.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-24T16:10:51+09:00" }
---

# ink-worker web pages

The Worker draws the pages of the old app (tag `nextjs-final`) in one
look of green and white (ticket 12; "Look" below):

| Path | Page | Cache |
| --- | --- | --- |
| `/` with `q`, `letter`, `domain`, `page` | Search and browse | `public, max-age=300` |
| `/results?…` | The results part of `/`, for the script (`noindex`) | `public, max-age=300` |
| `/entry/{id}` | One entry | `public, max-age=300` |
| `/about`, `/api-docs`, `/api-docs/reference/{page}` | Text pages | `public, max-age=300` |
| `/guide`, `/guide/jobs/{job}`, `/guide/{page}` | The guide (below) | `public, max-age=300` |
| `/setup.md` | The text that a coding agent follows (`text/markdown`, CORS `*`) | `public, max-age=3600`, as `llms.txt` |
| `/contact`, `/get-api-key`, `/sign-in/…` | Forms that post without JavaScript ([ACCOUNTS.md](ACCOUNTS.md)) | `no-store` |
| `/entry/{id}/suggest` | The correction form of one entry (`noindex`, not in the sitemap; below) | `no-store` |
| `/sitemap.xml`, `/robots.txt` | Every page and entry; `/results` is disallowed | `public, max-age=300` |
| Other paths outside `/api` | The 404 page | `no-store` |

The agent paths (`/mcp`, `/a2a`, `/utcp`, `/.well-known/agent-card.json`,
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

## Guide

`src/pages/guide/` (tickets 15 and 20). `guide::PAGES` (`list.rs`) is
the one list of the guide, in two parts. First seven jobs for people who
localise software: `/guide` (translate the texts of an app), then
`/guide/jobs/<name>`; each address is its own canonical address, with a
`<title>` and a description of what a person searches for. Then the seven
pages of "Do it yourself": Start (`/guide/start`), Get an API key, Use the
REST API, Connect your agent, Check a translation, Explain a concept,
Suggest terms while a person types. The jobs, the menu and its numbers,
"Back", "Next" (inside a part), the fold on a phone, the sitemap and the
job list of `setup.md` come from it. A new page is a new entry of the
list, a module and a template.

- **Job pages** (`jobs.rs`, `job_answers.rs`, `job_page.rs`,
  `templates/guide/job.html`, `jobs.css`): no left menu; the jobs as
  round links (one closed fold below 40rem, so that the chosen job is in
  view after a click), the line to paste (`Read <origin>/setup.md and
  follow it. Then …`), what the agent does, sends and changes, the request
  for later, and a real answer beside it: calls of the tools, made by
  their code and recorded like the boxes. The foot has the list of the
  agent (from `setup.md`) in a fold with a mark, and "Do it yourself".
  "Find a term" also has a search form to `/?q=`. The pages of "Do it
  yourself" link back to the jobs above their menu.
- **`/setup.md`** (`setup.rs`, `setup.md`): served with the origin of
  `PUBLIC_ORIGIN`, for GET and HEAD. Its tests: every tool name, the
  limits, the job list, the proof ("password") and the addresses are
  those of the code and of the data; it has fewer than 120 lines.
  `llms.txt` names it in our own instructions (`ink-tools`).

- **Frame.** The frame of the API pages (`docs.css`): the side column
  (numbered menu, a line at the left, the active page marked) and below
  64rem one closed fold, "Guide" and "4. Connect your agent". Text is at
  most 31rem wide (77 characters a line at most, so that Linux has a
  margin); the boxes take 40rem.
  Each section title links to itself (#). The "Next" card and "Back"
  end the page. `guide.css` has the rules of the guide only.
- **Boxes** (`guide/boxes.rs`): a command, a program (JavaScript and
  Python tabs), a whole file under its name (page 7), or a sentence for
  an agent in the text font, each with "Copy" (`ui.js`); then "You see:"
  and the answer in the one dark box (white on `--foreground`). Each
  JSON answer is an answer of the registry (`answers::get`, `send`,
  `mcp`; a key caller for page 2); a long answer leaves out lines, each
  gap one `…` line, and the page says so. The output of a program is
  made from the same data.
  The Python programs send their own `User-Agent`: Cloudflare answers the
  standard name of urllib with a 403, which `wrangler dev` does not show.
- **Recorded answers** (`guide/source.rs`, `guide/recorded.rs`): the
  Worker shows the answers that `recorded.rs` keeps, so a guide page
  needs no dictionary and calls no tool (`Page::needs_index` is false);
  its first request in an isolate costs less than a first search. A test
  draws every page with the recorded answers and with the tools on
  `data/dictionary.json`, and fails when a byte differs or an answer is
  not used. `GUIDE_RECORD=1 cargo test -p ink-worker --lib guide::source`
  and `cargo fmt` write the file again after a change of the data or of
  a tool. Addresses use
  `PUBLIC_ORIGIN`. The key is never on a page: the commands read
  `INK_API_KEY`, which `read -rs` sets without showing it.
- **Tests.** `guide/page_tests.rs`: each JSON answer is the answer of the
  command above it (with the rule of `cut::shown_in`), the words that
  page 2 quotes are on the account pages, one active link.
  `scripts/e2e_guide.py` (from `scripts/e2e-agent.sh`) runs every box of
  every guide page of the sitemap against `wrangler dev`; it makes each
  call of the real answer of a job again, and runs the `curl` commands of
  `/setup.md` (`scripts/e2e_guide_jobs.py`). Every box: the commands in
  bash, the programs in node and python3 with and without a key, the
  Claude Code commands in a new home and settings folder (`claude mcp list` must say
  connected, also with the key), the server of page 7 with the key and
  the changed web page, and compares each answer.
  `tests/browser/guide-suggest.test.mjs`: the web page of page 7 on
  another origin, without a key (CORS): one request 250 ms after the last
  key, a late answer ignored, arrow keys, Enter and Escape.
  `tests/browser/guide.test.mjs`: menu, active page, section links,
  Copy, the fold, no Copy button without JavaScript, lines under 80
  characters, no sideways scroll from 320 to 2560 px at A, A+ and A++.
  `tests/browser/guide-jobs.test.mjs`: a job is a link, the chosen job is
  in view after a click on a phone, the folds show a mark, Copy, the
  search form, without JavaScript, the keyboard focus.
- **Clients.** Page 4 names Claude Code, Claude, ChatGPT and VS Code,
  checked in their documentation on 2026-12-23 (ticket 15, Outcome). The
  page "MCP, A2A and UTCP" (ticket 16: its name has A2A; the address
  stays) keeps the addresses and the tools, shows one A2A request with
  its real answer, and links to page 4 for the set-up of a client and to
  pages 5 and 7. The reference pages of find_terms, check_translation and
  suggest_terms link to the guide page that uses them.

The side menu of the API pages can be taller than the window: `ui.js`
moves the menu, never the page, until the link of the open page shows. A
long address in a table breaks into lines, so that a phone shows all of
it. `tests/browser/docs.test.mjs` checks both at A, A+ and A++.

## Security headers

Every page sends `content-security-policy: default-src 'none';
script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self';
connect-src 'self'; form-action 'self'; base-uri 'none';
frame-ancestors 'none'`. No page has an inline script, style attribute
or event attribute, so no nonce is needed (`tests/pages.rs` checks 39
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
  by similarity (`ink_core::Order::ExactFirst`, ticket 11). A synonym
  counts like the headword in the similarity too (ticket 18). `/` and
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
"Copy", accessible name "Copy Entry ID", 32 px high; the target is above
24 px). The label stands on the baseline of the id; the button goes under
the id only when the two do not fit on one row (at 390 px with A+ they
fit).

## Correction of an entry

Directly below the facts of `/entry/{id}`, one link, "Suggest a
correction" (a round button, 36 px high, with a 44 px high target; no
script), opens `/entry/{id}/suggest`. That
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

## Look

One look, no themes. `public/assets/css/tokens.css` is the only sheet
that names colours (`tests/look.rs` checks it), in two sets:

| Token | Page (`:root`, `.on-page`) | Band (`.band`) |
| --- | --- | --- |
| `--background` | `#ffffff` | `#2e6b3a` |
| `--panel` | `#f4f6f4` | `#25572f` |
| `--line` | `#d8dfd9` | `#ffffff` |
| `--line-field` | `#7d877f` | – |
| `--foreground` | `#17233a` | `#ffffff` |
| `--muted` | `#38465c` | `#f1f8f2` |
| `--muted-soft` | `#54627a` | `#dfeee1` |
| `--accent` / `--accent-hover` | `#2e6b3a` / `#25572f` | `#ffffff` |
| `--wash` | `#e9f3ea` | – |
| `--bad` | `#b42318` | – |

The band is the header and the search area. `src/pages/contrast.rs`
checks every text colour on each of its grounds (4.5:1; the smallest are
`--muted-soft` on the band, 5.32:1, and on `--wash`, 5.43:1) and the field borders and the focus
ring (3:1; `--line-field` is 3.27:1 on `--wash`). The favicon is the logo
on `--accent` (`scripts/favicon.mjs` draws it); the mail colour is
`EMAIL_ACCENT` in `src/account/settings.rs`.

Shapes: the search bar and the buttons are round (`--radius-button`);
letters, the text-size buttons, selects and fields keep small corners.
Only what a visitor can click has a fill or a border.

**Search page.** The search bar is in the band, with words to try below
it (each one is a link to its search, and each has an exact entry:
`src/pages/home.rs`). Below are the letters and the domain (left), the
results, and on a wide page the column of the entry (right). The typed
text is marked in the headword, the English and the French terms
(`src/pages/mark.rs`: no case, the quotes ’ and ' are equal, the parts are
escaped by askama). A click on a result opens the entry in the column
(`public/assets/js/pane.js`): the entry part of `/entry/{id}`
(`templates/partials/entry.html`) with its own h2 and one copy of each id;
focus goes to its title, Close or Escape gives focus back to the result,
and a new search closes the column. A click with a modifier key, a failed
load, or a page without space for the column opens `/entry/{id}`, whose
Back link goes back to the results. Without JavaScript the letters and the
domain of a phone layout are outside the form and use the `form`
attribute.

**Text size.** `html { zoom }`: A is 1, A+ 1.2 (the default), A++ 1.5.
`public/assets/js/start.js` is a blocking script in `<head>`, before the
style sheets. It reads the size from `localStorage` (only known values)
and sets it on `<html>` before the body exists, so the size never jumps
(tested in Chromium). Media queries and `100vh` do not see the zoom: the
layout uses container queries, and the sticky columns are
`calc(100vh / var(--zoom) - var(--header))` high. Without JavaScript the
size is A+ and the size buttons are hidden. The language labels of the
header show only when the header has space (62rem).

**Widths.** The wide layout (side column, and the entry column on the
search page) needs a window of 64rem and a page of 56rem at the text
size. The content of the header and the pages with a side column (search,
contact, API pages) are at most `--frame` wide, in the middle:
`calc(1440px / var(--zoom))`, so 1440 px of the screen at each text size.
A bigger screen shows the layout of a 1440 px screen with white at both
sides; the green of the header and of the search band goes over the full
width, and the search bar keeps its 64rem. The header has the padding of
the side column (20px), so the logo starts at the line of its text and
"Get API Key" ends at the line of the text-size buttons. The narrow pages
(entry, about, sign-in) stay in the middle.

`tests/browser/pane.test.mjs` tests the column; `chrome.test.mjs` the
text size; `search.test.mjs` the words to try and the form without
JavaScript; `frame.test.mjs` the widths at 1920 and 2560 px.

## Fonts

`public/assets/fonts/` has the Google Fonts "latin" subsets, variable
woff2, each with its SIL Open Font License 1.1 (from the `google/fonts`
repository; no Reserved Font Name):

- Atkinson Hyperlegible Next (v2.001, weights 200–800) for all text;
  preloaded.
- Cormorant Garamond (v4.001) for the headwords and titles; preloaded.
- Inconsolata (v3.001) for code only; not preloaded.

All three have â, î, û and ’, and every character of
`data/dictionary.json` (checked with fontTools). Fallback faces with
metric overrides keep the layout while the fonts load (Atkinson on Arial:
ascent 99.55%, descent 31.97%, size 98.85%, from the widths of the
dictionary text). `--font-text`, `--font-display` and `--font-code` name
them.

## Differences from the pages of the old app

Compared in Chromium at 390, 768 and 1440 px, in mobayilo and catppuccin
latte, with the same data, before ticket 12. The look changed in ticket 12
("Look" above); these are the other differences.

**Fixed faults of the old pages**

| Fault | Fix |
| --- | --- |
| The header overflowed by 5 px at 640 px and wrapped "Get API Key" on three lines from 768 to about 1090 px. | The language labels show only when the header has space; the button does not wrap. |
| "Send message" wrapped on two lines at 390 px and touched its note. | The button is "Send", 44 px high; 12 px gap. |
| Text colours below WCAG AA (4.5:1) in eight of the ten themes. | One look; every text colour is 5.3:1 or more. |
| Status codes `#ef4444` were 2.3–3.9:1 on dark panels. | `--bad` `#b42318`. |
| The focus border of fields in catppuccin latte was 2.8:1. | Fields have `--line-field` (3.3:1 or more) and an `--accent` focus border (WCAG 1.4.11). |
| Focus was the browser default, hard to see in several themes; no skip link. | A 2 px accent ring (the search bar: a round ring); fields keep their border; "Skip to content" link. |
| Below 1024 px the API pages had no menu. | A menu (`<details>`) above the page. |
| The textarea hint was 12 px below the field, the input hints 6 px. | 6 px for all. |
| Below 768 px the header had no link to "Get API Key" or "Contact". | The header keeps "Get API Key" on a phone; the footer links to Contact (`tests/browser/account.test.mjs`). |

**Changed content**

- The API pages describe `/api/v1` (no key needed to start; 30 or 120
  requests per minute; 20 or 100 results), MCP, A2A and UTCP (new page
  "MCP, A2A and UTCP"), the legacy routes (new page "Legacy Routes") and
  `GET /api/v1/translate` (new page "Translate Term"). The numbers come
  from `src/pages/facts.rs`. The old addresses stay.
- Ticket 14 added the group "Texts": "Find Terms" (`POST
  /api/v1/find-terms`), "Check Translation" (`POST
  /api/v1/check-translation`) and "Suggest Terms" (`GET
  /api/v1/suggest`). A `POST` page lists the body fields of the input
  schema, shows the request with its JSON body in five languages and the
  real answers of `Registry::handle`, and has no "Try It" link (a link is
  a `GET`). The API reference has 15 pages.
- After the merge with ticket 03, the API pages were checked against the
  real answers and corrected: the path parameter is `{id}`, not
  `{entry_id}`; a list is `results` with `max_limit`, not `data`; a
  translation is `{term, matches, note}` and the domains are
  `{domains: […]}`, not arrays; `q` is optional; only List Terms takes
  `page` and `limit`; `X-API-Key` and `bearer` in any case work on
  `/api/v1`; a missing key is never a 401 there, a key that is not valid
  is (with `WWW-Authenticate`); each endpoint lists only the statuses
  that it can give (400, 404, 405, 413, 503 were missing or wrong); the
  site limit of 300 and `Retry-After` are named. The set-up of an MCP
  client is on guide page 4 (ticket 15).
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
- The search page has words to try, marks the typed text and opens an
  entry in a column (above). The pager says "Previous" and "Next".
