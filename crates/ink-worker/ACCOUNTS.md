---
type: Reference
title: ink-worker accounts
description: Sign-in by email (6-digit code or link), the API key page, the contact form and the key import of the Worker, with the order of the checks, the settings, what is logged, and every place where it differs from the Next.js app or from the kit README.
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T17:38:11+09:00" }
---

# ink-worker accounts

Ticket 05 (`docs/rust-migration/tickets/05-accounts.md`). The rules come
from the kit crates `passwordless-auth`, `passwordless-email`,
`mail-delivery` and `api-tokens` (tag `v0.2.0`); this Worker only wires
them. Local set-up, settings, the import and the logs:
`docs/RUNBOOK-ACCOUNTS.md`; the import on Cloudflare, step by step:
`docs/RUNBOOK-CUTOVER.md`, Part C.

## Routes

| Path | Method | Answer |
| --- | --- | --- |
| `/get-api-key` | GET | Signed out: the email form. Signed in: the key list and the create form. |
| `/sign-in` | POST `email`, `next` | Sends the code and the link; `303` to `/sign-in/code`. Same answer for every address. 10 a minute for one client. |
| `/sign-in/code` | GET, POST `code` | The code form; a right code makes the session and goes to `next`. |
| `/sign-in/link` | GET, POST | GET shows the confirm page (no sign-in yet); its button POSTs. |
| `/sign-out` | POST `csrf`, `scope` | Ends the session (`sql::retire_session`); with `scope=everywhere`, every session of the account and its open sign-in codes and links (`sql::retire_principal_sessions`, one batch). API keys keep working. |
| `/get-api-key` | POST `action`, `csrf`, … | `create` (with `seen` and an optional `name`) or `revoke` (with `id`). |
| `/contact` | GET, POST | The form; the POST sends the message. |

`next` is a path from a fixed list (`account::form::NEXT_PAGES`), else
`/get-api-key`. Other methods: 405 with the `allow` of the path. Every
answer of these paths, the 405, 413, 429 and 500 pages too, is
`no-store` with `Referrer-Policy: strict-origin`: one function
(`pages::account::finish`) applies both where an account answer becomes a
response (`GET /contact` goes through the account handler too). The
sign-in pages are also `noindex`.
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
5. The handler. `POST /sign-in` first runs the mail limits (below); no
   mail provider: `/sign-in` and `/contact` answer 503 and store nothing.

## Mail limits

`src/mail_limits.rs`, before any D1 write and before the mail; every
level refuses when its counter fails (no mail without a count):

| Level | Limit | Counted |
| --- | --- | --- |
| `RATE_LIMIT_SIGN_IN` (2036) | 10 a minute | client (an IPv6 /64), `POST /sign-in` |
| `RATE_LIMIT_CONTACT` (2035) | 5 a minute | client, a valid `POST /contact` with a provider |
| `RATE_LIMIT_MAIL_NETWORK` (2037) | 30 a minute | the IPv6 /48 of the client (IPv4 whole), both routes together |

The network level counts only a request that its client level let pass,
so one client cannot use up the budget of its network (review M1). Over a
limit: a 429 page with `Retry-After: 60`, the same for every typed
address. The daily limits come before the cutover
(`docs/RUNBOOK-ACCOUNTS.md`, "Daily limits").

## Sign-in

- The address is trimmed and in lower case; it must be a mail recipient
  of `mail-delivery` and a principal of `api-tokens`.
- `issue` and `decide` of `passwordless-auth`; the email is
  `passwordless-email` (code and link). The pending cookie
  `__Host-sign-in-pending` ties the code to the browser.
- **Limits.** The mail limits (above) run before the form is read; the
  kit's own limits per address and per client come after them.
- **Email.** The accent is `15803d` (`account::settings::EMAIL_ACCENT`):
  white on it and it on white are 5.0:1 (a test computes it).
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
  of that POST; it is never emailed and never shown again. A "Copy"
  button (the one of the API pages, `ui.js`) copies it; without
  JavaScript the button is hidden and Ctrl/Cmd+A in the read-only field
  takes the whole key.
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
  `ctx.wait_until`, on the legacy routes and the agent surface, only after
  an answer with a 2xx status (`caller::used_after`; never after a 403,
  404 or 500). A failure is logged as "key touch failed" and never fails
  the request.
- **Sign out everywhere** (second button on the key page): same-origin
  and CSRF checks, then one batch with the principal of the session; the
  sentence next to it says that API keys keep working.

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

- **Mail volume.** The limits count per minute, not per day. One IPv6 /48
  can still cause about 43,000 sign-in emails a day (30 a minute; at most
  50 a day to one address), and more when it reaches several Cloudflare
  locations. Two clients of a shared /48 can use up its 30 a minute, and
  then nobody of that /48 can sign in or send a message for that time.
  The daily limits (`docs/RUNBOOK-ACCOUNTS.md`) must close this before
  the cutover.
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
stay off in `wrangler.jsonc`, because they record the full URL; the same
holds for `wrangler tail` and a Logpush job with the URL or the referrer
(`docs/RUNBOOK-ACCOUNTS.md`). The e2e script searches the Worker log for
each of these. No `Debug` of a new type shows an address, a cookie, a
body or a query: `ContactForm`, `PageRequest`, `PageReply` and `Page`
print lengths, names and kinds; the import's `Import` and `Revokes`
print counts only.

## Clean-up

A cron (`17 3 * * *`) runs the kit's `sql::prune` statements.

## Tests

| Test | What |
| --- | --- |
| `src/account/*` (unit) | Routes, settings, address, form, dates, subject, contact, keys. |
| `tests/account_pages.rs`, `tests/account_outcomes.rs`, `tests/account_session.rs` | Headers, focus, escaping and texts of the pages; the 429, maybe-sent and no-count pages; `finish` on every answer; sign out everywhere; the copy button. |
| `tests/legacy.rs`, `tests/surface_keys.rs`, `tests/touch.rs` | A key is marked used only after a 2xx answer. |
| `tests/mail_limits.rs`, `tests/schema.rs` | The mail limits (31 /64s of one /48, a shared budget, no count after a client refusal); bindings, migration, logs off. |
| `scripts/e2e-accounts.sh` | 114 checks with a real Mailpit (needs `scripts/e2e.sh` first); also a send with an unknown outcome (the mail URL is Mailpit's SMTP port), two creates at the same time, one /48, sign out everywhere, the answer rules, and the import's check file and `--revokes` on the local D1. |
| `tests/browser/account.test.mjs` | Keyboard, focus, the confirm button with and without JavaScript, no `Referer` with the link token, phone links, overflow and CSP at 390, 768 and 1440 px in two themes. |
| `tests/browser/account-keys.test.mjs`, `account-referrer.test.mjs` | The copy button with and without JavaScript; sign out everywhere with two browsers and an open code; the 429 page of a link address. |

`E2E_SERVE=1 bash scripts/e2e-accounts.sh` keeps the Worker and Mailpit
running; then `BASE_URL=https://localhost:8793 npm run test:browser`.
`bash scripts/accounts-browser.sh` does both and stops them (CI).

## Measurements

Same machine and method as the README, 2026-12-22. The first request of
an isolate does not run account code, and it is not slower within the
noise; the Wasm is larger, mostly from the three new kit crates.

| What | Before (ticket 04 merge, CTO) | After (second review) | After (review fixes, under load) |
| --- | --- | --- | --- |
| `build/index_bg.wasm` | 1,124,474 B, 410,602 B gzip -9 | 1,355,619 B, 500,857 B gzip -9 | 1,360,266 B, 503,014 B gzip -9; with ticket 06: 1,361,027 B, 503,348 B gzip -9 |
| Upload (`wrangler deploy --dry-run`) | — | 1,370.69 KiB, gzip 508.09 KiB | 1,375.23 KiB, gzip 510.12 KiB; with ticket 06: 1,375.97 KiB, gzip 510.44 KiB |
| First `/api/internal/terms?q=computer` (`cpu.sh 10`) | 4.81–5.15 ms | 4.91–5.46 ms, median 5.07 | 5.40–7.44 ms, median 5.53; again 5.35–5.81 ms, median 5.66 |
| First `/?q=computer` (`cpu.sh 10`) | 5.41–5.54 ms | 5.15–6.12 ms, median 5.30 | 5.81–7.17 ms, median 6.57; again 5.79–6.40 ms, median 5.87 |
| First `/api/v1/terms?q=computer` (`cpu.sh 6`, command in the README) | 7.36–8.91 ms, median 7.80 | 7.39–7.88 ms, median 7.68 | 8.38–9.31 ms, median 8.72; again 7.93–9.97 ms, median 9.34 |
| Start-up (`wrangler check startup`, sampled time, 3 runs) | 4.8–6.7 ms | 5.4, 5.4, 5.4 ms | 7.3, 10.8, 11.3 ms |

The last column was measured with a load average of 6.4 from other
programs. Start-up rose by the same part, and no code of the review
fixes runs at start-up or on these paths without a key (one `None`
check after the answer). The rise is most likely load; measure again
on a quiet machine before the cutover.

Warm requests are unchanged (search 0.47–0.94 ms, `/` 0.23–0.78 ms).
Not measured: the CPU time of a sign-in or a key creation, and a
deployed Worker.
