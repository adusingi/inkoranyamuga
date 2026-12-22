---
type: Reference
title: ink-worker accounts
description: Sign-in by email (6-digit code or link), the API key page, the contact form and the key import of the Worker, with the order of the checks, the settings, what is logged, and every place where it differs from the Next.js app or from the kit README.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T15:46:38+09:00" }
---

# ink-worker accounts

Ticket 05 (`docs/rust-migration/tickets/05-accounts.md`). The rules come
from the kit crates `passwordless-auth`, `passwordless-email`,
`mail-delivery` and `api-tokens` (tag `v0.2.0`); this Worker only wires
them. Local set-up, settings and the import: `docs/RUNBOOK.md`.

## Routes

| Path | Method | Answer |
| --- | --- | --- |
| `/get-api-key` | GET | Signed out: the email form. Signed in: the key list and the create form. |
| `/sign-in` | POST `email`, `next` | Sends the code and the link; `303` to `/sign-in/code`. Same answer for every address. 10 a minute for one client. |
| `/sign-in/code` | GET, POST `code` | The code form; a right code makes the session and goes to `next`. |
| `/sign-in/link` | GET, POST | GET shows the confirm page (no sign-in yet); its button POSTs. |
| `/sign-out` | POST `csrf` | Ends the session (`sql::retire_session`). |
| `/get-api-key` | POST `action`, `csrf`, … | `create` (with `seen` and an optional `name`) or `revoke` (with `id`). |
| `/contact` | GET, POST | The form; the POST sends the message. |

`next` is a path from a fixed list (`account::form::NEXT_PAGES`), else
`/get-api-key`. Other methods: 405 with the `allow` of the path. Every
answer of these paths is `no-store`; the sign-in pages are also `noindex`.
The cached pages (`/`, `/about`, the docs) never read the session: the
header always shows "Get API Key".

## Order of the checks

1. The site limit (300 a minute for one client), before any other work.
2. `PUBLIC_ORIGIN`: missing or not valid gives the 500 page; the log
   names the variable. Sign-in also needs `https://` (the `__Host-`
   cookies need `Secure`).
3. For a POST: `request_is_same_origin` (403 page), then the body limit
   from `Content-Length` before the body is read (4 KiB; 16 KiB for
   `/contact`; 413), then a form with a duplicate field is refused.
4. Where there is a session: the CSRF value of the session
   (`csrf_matches`, 403).
5. The handler. `POST /sign-in` first counts the client at
   `RATE_LIMIT_SIGN_IN` (below). No mail provider: `/sign-in` and
   `/contact` answer 503 and store nothing.

## Sign-in

- The address is trimmed and in lower case; it must be a mail recipient
  of `mail-delivery` and a principal of `api-tokens`.
- `issue` and `decide` of `passwordless-auth`; the email is
  `passwordless-email` (code and link). The pending cookie
  `__Host-sign-in-pending` ties the code to the browser.
- **Limit.** `RATE_LIMIT_SIGN_IN`: 10 `POST /sign-in` a minute for one
  client (namespace 2036), refuse when the counter fails
  (`passwordless-auth` README, risk 4). It runs before the form is read
  and before any D1 write, so the 429 page (with `Retry-After: 60`) is the
  same for every typed address. The kit's own limits per address and per
  client come after it.
- **Unknown send.** When `mail-delivery` gives `Unknown` (time-out,
  network, 5xx, 408/409/429), the email may arrive. The answer is the code
  form (202) with the pending cookie, so its code works, and the text
  "the email may not arrive". It never sends again by itself. A clear
  rejection (`Rejected`) is the 503 page of today.
- After five wrong codes, the right code is refused too (kit rule).
- The link page shows the address and a button. The button works
  without JavaScript; `confirm.js` keeps it disabled until a pointer
  move, a key or 500 ms of focus, so a link scanner that runs scripts
  cannot click it at once. A used or old link shows "This link no longer
  works."
- The session cookie is `__Host-session` (30 days, `HttpOnly`, `Secure`,
  `SameSite=Lax`).

**Difference from the kit README.** It asks for `Referrer-Policy:
no-referrer` on the confirm page. With it, Chromium sends `Origin: null`
on the form POST (Fetch standard, "append a request `Origin` header"),
and `request_is_same_origin` refuses the click. The sign-in pages send
`strict-origin`: a `Referer` is only the origin, so the address with the
link token goes nowhere, not even to this site (script, styles, the next
page), and the POST keeps its `Origin`. `tests/browser/account.test.mjs`
proves both. The kit README ("The confirm page") and the starter have
this fault; the starter's e2e uses curl, so it does not see it.

## Keys

- The list shows name, hint (`ink_live_` and 4 characters), created, last
  used and revoked. Imported keys appear for their owner's address.
- `create` uses `CreateMode::Replace`. The page says before the click
  that the current key stops working. The new key is only in the answer
  of that POST; it is never emailed and never shown again.
- **Loaded again.** The form holds `seen`: the id of the newest active
  key that the user saw (`none` without one). When it no longer matches,
  nothing is made; the page shows the list and "Your keys changed since
  this page was made, so no key was made."
- **Unknown outcome.** When D1 fails during `create`, the key may be
  made: 503, the list, "A key was maybe made, but it cannot be shown. …"
  and no retry.
- **After the create**, the list is read again, and the key is shown only
  while that list has it active. Otherwise: 409, the list and "Another
  request made a new key at the same time …". A failed read: the
  "maybe made" answer.
- `revoke` of an id that is not the user's: 404, nothing changes.
- The name is optional ("API key" when empty), at most what
  `api_tokens::check::name` accepts.
- `last_used_at`: `sql::touch` with the default interval, in
  `ctx.wait_until`, on the legacy routes and the agent surface. A failure
  is logged as "key touch failed" and never fails the request.

## Contact

Fields, checks, error texts, subjects and the success text are those of
`src/app/api/contact/route.ts`, purpose `api_key_rotation` too. The mail
has an escaped HTML part and a text part, from `noreply@mobayilo.com`
("Inkoranyamuga") to `CONTACT_EMAIL`, reply-to the visitor's address in
lower case. The name in the subject keeps only characters that the
display-text rule of `mail-delivery` accepts (each one is tried with
`Message::new`, because the kit does not export the rule), with runs of
spaces made one, at most 80 characters; an empty result is "a visitor".
A line break in the name is dropped, so the subject stays one line; an
address with a line break is refused ("Valid email required.").

Limit: `RATE_LIMIT_CONTACT`, 5 a minute for one client, refuse when the
counter fails; it counts only a valid message with a configured provider.
The sixth is a 429 page with `Retry-After: 60`. After a refused or failed
send, the form keeps what the visitor typed. An `Unknown` send outcome
says that the message was maybe sent and that a second send can make a
copy (202, the text stays); a `Rejected` one says "Failed to send
message." (503) as today. When the dictionary did not load, the page
names no term count.

## Known limits

- **Two creates at the same time.** The guard (`seen`) reads the list,
  then the create batch runs: two steps. Two equal `POST`s at the same
  moment can both pass it; the later batch then revokes the key of the
  earlier one. The account always ends with one active key (the batch of
  `CreateMode::Replace` is atomic), and a page shows its key only when
  the list read after the create has it active. A revoke between that
  read and the answer is still possible: that page then shows a key that
  no longer works. To close it, the kit needs a guarded replace in the
  batch, for example `CreateMode::ReplaceIf { newest_active: Option<i64> }`:
  revoke and insert only while the newest active id of the principal is
  the given one, else insert nothing (no row, as for `AtMost`).

## Logs

No log holds a query string, a form body, a cookie, an address, a code,
a token, a key or a hint; the logs name a setting or a step. Workers Logs
stay off in `wrangler.jsonc`, because they record the full URL. The e2e
script searches the Worker log for each of these.

## Clean-up

A cron (`17 3 * * *`) runs the kit's `sql::prune` statements.

## Tests

| Test | What |
| --- | --- |
| `src/account/*` (unit) | Routes, settings, address, form, dates, subject, contact, keys. |
| `tests/account_pages.rs`, `tests/account_outcomes.rs` | Headers, focus, escaping and texts of the pages; the 429, maybe-sent and no-count pages. |
| `tests/legacy.rs`, `tests/surface_keys.rs`, `tests/touch.rs` | Only an admitted key is marked used. |
| `tests/page_limit.rs`, `tests/schema.rs` | The contact and sign-in limits; bindings, migration, logs off. |
| `scripts/e2e-accounts.sh` | 86 checks with a real Mailpit (needs `scripts/e2e.sh` first); also a send with an unknown outcome (the mail URL is Mailpit's SMTP port) and two creates at the same time. |
| `tests/browser/account.test.mjs` | Keyboard, focus, the confirm button with and without JavaScript, no `Referer` with the link token, phone links, overflow and CSP at 390, 768 and 1440 px in two themes. |

`E2E_SERVE=1 bash scripts/e2e-accounts.sh` keeps the Worker and Mailpit
running; then `BASE_URL=https://localhost:8793 npm run test:browser`.

## Measurements

Same machine and method as the README, 2026-12-22. The first request of
an isolate does not run account code, and it is not slower within the
noise; the Wasm is larger, mostly from the three new kit crates.

| What | Before (ticket 04 merge, CTO) | After |
| --- | --- | --- |
| `build/index_bg.wasm` | 1,124,474 B, 410,602 B gzip -9 | 1,355,619 B, 500,857 B gzip -9 |
| Upload (`wrangler deploy --dry-run`) | — | 1,370.69 KiB, gzip 508.09 KiB |
| First `/api/internal/terms?q=computer` (`cpu.sh 10`) | 4.81–5.15 ms | 4.91–5.46 ms, median 5.07 |
| First `/?q=computer` (`cpu.sh 10`) | 5.41–5.54 ms | 5.15–6.12 ms, median 5.30 |
| First `/api/v1/terms?q=computer` (`cpu.sh 6`, command in the README) | 7.36–8.91 ms, median 7.80 | 7.39–7.88 ms, median 7.68 |
| Start-up (`wrangler check startup`, sampled time, 3 runs) | 4.8–6.7 ms | 5.4, 5.4, 5.4 ms |

Warm requests are unchanged (search 0.47–0.94 ms, `/` 0.23–0.78 ms).
Not measured: the CPU time of a sign-in or a key creation, and a
deployed Worker.
