---
type: Reference
title: ink-worker accounts
description: Sign-in by email (6-digit code or link), the API key page, the two message forms (contact and the correction of an entry) and the key import of the Worker, with the order of the checks, the minute and daily limits, the settings, what is logged, and every place where it differs from the Next.js app or from the kit README.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T10:38:52+09:00" }
---

# ink-worker accounts

Ticket 05 (`docs/rust-migration/tickets/05-accounts.md`). The rules come
from the kit crates `passwordless-auth`, `passwordless-email`,
`mail-delivery`, `api-tokens`, `rate-limit` and `forms` (tag `v0.4.0`;
`forms` since ticket 10); this Worker only wires them. Local set-up, settings, the import and the logs:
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
| `/contact` | GET, HEAD, POST | The message form; the POST sends the message. `?mode=api-key-rotation`: the form of a key rotation request (the email is required). 5 a minute for one client. |
| `/entry/{id}/suggest` | GET, HEAD, POST | The correction form of one entry (`PAGES.md`); the POST sends the suggestion. `noindex`. 404 for an unknown id. Same limits as `/contact`. |

`next` is a path from a fixed list (`account::form::NEXT_PAGES`), else
`/get-api-key`. Other methods: 405 with the `allow` of the path. Every
answer of these paths, the 405, 413, 429 and 500 pages too, is
`no-store` with `Referrer-Policy: strict-origin`: one function
(`pages::account::finish`) applies both where an account answer becomes a
response (the `GET` of both message pages goes through the account
handler too). The sign-in pages and the correction page are also
`noindex`.
The cached pages (`/`, `/about`, the docs) never read the session: the
header always shows "Get API Key".

## Order of the checks

1. The site limit (300 a minute for one client), before any other work.
2. `PUBLIC_ORIGIN`: missing or not valid gives the 500 page; the log
   names the variable. Sign-in also needs `https://` (the `__Host-`
   cookies need `Secure`).
3. For a POST of the sign-in and key pages: `request_is_same_origin`
   (403 page), then the body limit from `Content-Length` before the body
   is read (4 KiB; 413), then a form with a duplicate field is refused.
   The message forms have the order of the `forms` README instead
   (section "Message forms").
4. Where there is a session: the CSRF value of the session
   (`csrf_matches`, 403).
5. The handler. `POST /sign-in` first runs the minute limits (below); no
   mail provider: `/sign-in` answers 503 and the message forms say "Your
   message is not sent"; nothing is stored or counted for a day.

## Mail limits

Two kinds, both before the mail, and every level refuses when its
counter fails (no mail without a count). The client is
`CF-Connecting-IP` as `rate_limit::ClientKey` keys it (an IPv6 /64, or
the IPv4 address); its network is `rate_limit::NetworkKey` (the IPv6
/48, or the IPv4 address, also inside IPv6).

**Minute limits** (`src/mail_limits.rs`, the rate-limit bindings, before
any D1 write):

| Level | Limit | Counted |
| --- | --- | --- |
| `RATE_LIMIT_SIGN_IN` (2036) | 10 a minute | client, `POST /sign-in` |
| `RATE_LIMIT_CONTACT` (2035) | 5 a minute | client, every same-origin `POST` of `/contact` and `/entry/{id}/suggest` together |
| `RATE_LIMIT_MAIL_NETWORK` (2037) | 30 a minute | the network of the client, sign-in and messages together |

The network level counts only a request that its client level let pass,
so one client cannot use up the budget of its network (review M1). Its
counter key is the client key of the network's address
(`mail_limits::network_counter`: `client:2001:db8:77::/64` for the /48
`2001:db8:77::/48`), the key of before kit 0.3.0. Over a limit: a 429
page with `Retry-After: 60`, the same for every typed address.

**The minute limits are approximate** (Cloudflare documentation, the
rate-limit binding, "Accuracy"). Each running copy of the Worker counts
with its own local count and shares it with the other copies in the
background, and each Cloudflare location counts on its own. So requests
on separate connections, which can reach different copies, can pass the
number; a flood on one connection is stopped (seen on the preview:
`docs/rust-migration/reviews/06-comparison.md`). The daily limits below
are exact: each is one guarded insert in D1.

**Daily limits** (D1, the last 24 hours, one guarded insert each, so
parallel requests cannot pass a limit together; the counts are for all
Cloudflare locations together):

| Route | Limit | Where |
| --- | --- | --- |
| `POST /sign-in` | 200 emails a day for one network, 50 for one client, 50 for one address (3 of them with a code), 10 for one address from one client | `passwordless-auth` 0.3.0, `sql::RECORD_SEND`, table `passwordless_sends` |
| `POST /contact`, `POST /entry/{id}/suggest` | together 30 messages a day for one client, 60 for one network, 200 for the whole site; one send for one stamp | `forms` 0.4.0, `sql::record`, `account::message::DAILY`, table `form_sends` (migration `0006`) |

Both tables hold keyed digests (HMAC with a key from `AUTH_MASTER_KEY`)
and times, never an address, a name or a message. A new
`AUTH_MASTER_KEY` starts every daily count again. The table
`contact_sends` (`0005`) is no longer written; the cron still prunes it,
and a later migration removes it (during a deploy the Worker of before
still writes to it).

## Sign-in

- The address is trimmed and in lower case; it must be a mail recipient
  of `mail-delivery` and a principal of `api-tokens`.
- `issue` and `decide` of `passwordless-auth`; the email is
  `passwordless-email` (code and link). The pending cookie
  `__Host-sign-in-pending` ties the code to the browser.
- **Limits.** The minute limits (above) run before the form is read; the
  kit's daily limits per address, client and network come after them, in
  the issue batch. The network digest is
  `limit_subject(app, "network", NetworkKey)`. A reached limit sends
  nothing and gives the same neutral answer as a send
  (`SendRefusal::LimitReached`). A failed limiter
  (`SendRefusal::LimiterUnavailable`: D1 failed, or migration `0004` did
  not run) sends nothing, logs `send limit: storage failed` and answers
  the 503 page "Email unavailable"; it does not depend on the address.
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
- `create` uses `CreateMode::Replace { newest_seen }` (kit 0.3.0). The
  page says before the click that the current key stops working. The new
  key is only in the answer of that POST; it is never emailed and never
  shown again. A "Copy" button (the one of the API pages, `ui.js`) copies
  it; without JavaScript the button is hidden and Ctrl/Cmd+A in the
  read-only field takes the whole key.
- **The guard.** The form holds `seen`: the id of the newest active key
  that the page showed (`none` without one). The batch stores the new
  key, and revokes the older ones, only while that id is still the newest
  active key; the check is in the insert, so it holds against parallel
  requests. Else nothing is stored or revoked: 409, the list and "Your
  keys changed since this page was made, so no key was made." This covers
  a create loaded again, an older tab, and the other of two creates of
  one page at the same time. A `seen` that is neither `none` nor an id
  gives the same answer.
- **The outcome** comes from `Create::stored_id` on the ids of both
  results. When the batch fails, or its results are not what the kit
  expects, the batch never runs again: `Create::find_new` asks for the
  new key by its digest. Found: the key is shown. Not found: 503 and "No
  key was made: the request failed." The question fails too: 503, the
  list and "A key was maybe made, but it cannot be shown. …".
- **After a create** the list is read again. When that read fails, the
  key is still shown (it is the only answer with it), with an empty list
  and "Your new key is made and works. The list of your keys cannot be
  loaded now …".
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

## Message forms

Two pages, one form (`account::message::FORM`, the form name `contact`):
`/contact` and `/entry/{id}/suggest` (the page: `PAGES.md`). The fields
are `message` (2 to 1000 characters, at most 2 links, required) and
`email` (optional; required for a key rotation request), with the stamp
and the trap of `Form::hidden_fields`. The keys are
`FormKeys::new` with `AUTH_MASTER_KEY` (`settings::form_keys`); there is
no new secret. The handler is `src/account_glue/message.rs`.

**Order of a POST** (the `forms` README):

1. `forms::check_request`: the same origin and the declared size
   (`Form::max_body_bytes`, 21,720 bytes); a refusal (403, 413) shows the
   form again with "Your message is not sent. Write it in this form, then
   send it from this page."
2. The minute limits (above), before the body is read. Over a limit: the
   429 page "Message not sent" with `Retry-After: 60`; it cannot keep the
   text, so it says "Go back, wait one minute, then send it again."
3. Without `AUTH_MASTER_KEY`: 503, nothing is read or sent; the `GET` (503)
   says "Messages cannot be sent now" at once (no stamp, no button that
   can pass).
4. `Form::receive`: the body, the trap, the stamp (at least 3 seconds and
   at most one day old) and the fields. Every refusal keeps the text and
   gives a new stamp: a field problem (422) marks the field with a plain
   text (`account::message::FieldProblem`); too fast (422) says to wait a
   few seconds; too old (422), a filled trap and a stamp of another key
   (400) say "Your message is not sent yet. Send it again."
5. The message is built and checked (`message_mail::prepare`); a message
   over the size of `mail-delivery` is a field problem, before any count.
   No mail provider or no `CONTACT_EMAIL`: 503, nothing counted.
6. `sql::record`: one D1 batch that stores the stamp once and checks the
   daily limits. A stamp already used: 409 "This form was already sent";
   a reached limit: 429 with `Retry-After: 86400` (the window slides);
   a failed batch (D1, or migration `0006` did not run): 503 "Your
   message is not sent. Try again in a few minutes." Nothing is sent in
   these cases.
7. One send. `Sent`: "Thank you", and the form is empty. `Unknown`: 202,
   the message was maybe sent, the text stays. `Rejected`: 503.

**The email** goes from `noreply@mobayilo.com` ("Inkoranyamuga") to
`CONTACT_EMAIL`, reply-to the visitor's address only when there is one.
The subject is "[Inkoranyamuga] Feedback", "[Inkoranyamuga] API key
rotation request from {address}" or "[Inkoranyamuga] Correction:
{headword} ({id})"; a text for the subject keeps only display text
(`is_display_text`). The body gives first the entry id and its link,
then the visitor text, then a separator and the facts of the entry today
(each cut at 800 characters). In the HTML part (escaped by askama) the
visitor text is in a framed block; in the text part each of its lines
starts with "> ". With 1000 characters, the worst message of the whole
dictionary is 11,360 bytes; a unit test checks that it fits in the
16 KiB of `mail-delivery`. When the dictionary did not load, `/contact`
names no term count, and the correction page is the 500 page.

## Known limits

- **Mail volume.** The minute limits allow 30 mails a minute from one
  IPv6 /48; the daily limits bound the day. One network causes at most
  200 sign-in emails and 60 messages a day; one IPv4 address at most 50
  sign-in emails (its client limit binds first) and 30 messages. Nothing
  counts all sign-in emails of the site (kit risk 4): K networks cause up
  to 200 · K a day. The team inbox gets at most 200 messages a day.
- **One network can block itself for a day.** Four /64 clients of one /48
  can use up the 200 sign-in emails of that /48 for a day (kit risk 11),
  and two clients its 60 messages. Where many customers share
  one /48 (some mobile and home providers), they block all of them. Two
  clients of a /48 can still use up its 30 a minute.
- **The message forms can be blocked for everybody for a day.** 7
  clients in 4 networks (for example 7 IPv4 addresses) can send the 200
  messages of the site in a day; then nobody can send a message or a
  correction until the oldest is 24 hours old. This is the price of a cap on the mails to the
  team inbox. The answer says so; the owner can still be reached by mail.
- **A create and a revoke at the same time.** Of two creates of one page,
  exactly one stores (the guarded replace of kit 0.3.0 closed the limit
  "Two creates at the same time"). A revoke of the new key between the
  create and its answer is still possible; the page then shows a key that
  no longer works, and the list read after the create shows it revoked.

## Logs

No log holds a query string, a form body, a cookie, an address, a code,
a token, a key or a hint; the logs name a setting or a step. Workers Logs
stay off in `wrangler.jsonc`, because they record the full URL; the same
holds for `wrangler tail` and a Logpush job with the URL or the referrer
(`docs/RUNBOOK-ACCOUNTS.md`). The e2e script searches the Worker log for
each of these. No `Debug` of a new type shows an address, a cookie, a
body or a query: `Typed`, `PageRequest`, `PageReply` and `Page` print
lengths, names and kinds; the import's `Import` and `Revokes`
print counts only.

## Clean-up

A cron (`17 3 * * *`) runs the kit's `sql::prune` statements of
`passwordless-auth` as one batch, then `forms::sql::prune` (the rows of
`form_sends` older than 7 days), then `contact_sends::prune` (the rows of
`contact_sends` older than one day, until a later migration removes the
table).

## Tests

| Test | What |
| --- | --- |
| `src/account/*` (unit) | Routes, settings, address, form, dates, subject, keys; the message form, its problem texts, and its email (escaping, "> " lines, the order, the worst size of the whole dictionary). |
| `tests/message_pages.rs` | Both message pages: headers, focus, the texts of every outcome, the stamp and the trap, escaping, the long definition. |
| `tests/account_pages.rs`, `tests/account_outcomes.rs`, `tests/account_session.rs` | Headers, focus, escaping and texts of the pages; the 429, maybe-sent and no-count pages; `finish` on every answer; sign out everywhere; the copy button. |
| `tests/legacy.rs`, `tests/surface_keys.rs`, `tests/touch.rs` | A key is marked used only after a 2xx answer. |
| `tests/mail_limits.rs`, `tests/schema.rs` | The minute limits (31 /64s of one /48, a shared budget, no count after a client refusal, the counter keys of before 0.3.0); bindings, logs off; `0004` is `MIGRATION_0_3` and `0003` + `0004` give `sql::SCHEMA`. |
| `tests/schema.rs` | `0006` is `forms::sql::SCHEMA` after its comment. |
| `scripts/e2e-accounts.sh` | 161 checks with a real Mailpit (needs `scripts/e2e.sh` first); also a send with an unknown outcome (the mail URL is Mailpit's SMTP port), two creates of one page at the same time (one key, the other answer "keys changed"), one /48, sign out everywhere, the answer rules, and the import's check file and `--revokes` on the local D1. `e2e_accounts/messages.sh`: every layer of `forms` on both message pages, and the exact email in Mailpit once. `e2e_accounts/daily.sh`: the daily limits per client, network and site on `form_sends`, the cron, a refused send that counts, and the wrong order (no `0004`, no `0006`: 503 and nothing sent). |
| `tests/browser/account.test.mjs` | Keyboard, focus, the confirm button with and without JavaScript, no `Referer` with the link token, phone links, overflow and CSP at 390, 768 and 1440 px in two themes. |
| `tests/browser/account-keys.test.mjs`, `account-referrer.test.mjs` | The copy button with and without JavaScript; sign out everywhere with two browsers and an open code; the 429 page of a link address. |
| `tests/browser/suggest.test.mjs` | The correction: two clicks and one text, keyboard only, without JavaScript, a refusal keeps the text, a filled trap then a second send, 320, 390 and 1440 px in two themes, contrast. |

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

**Kit 0.3.0 and the daily limits** (ticket 07, step 3, 2026-12-22). The
first request of an isolate runs no account code. Two builds, measured
in four turns (before, after, before, after, …), each turn 6 new
isolates with only the measured request (`CPU_PATHS="/api/v1/terms?q=computer"
bash scripts/cpu.sh 6`; with three paths a round the anonymous limit of
30 a minute refused later rounds), load average 3.6–5.0 from other
programs:

| What | Before (ticket 06 merge) | After |
| --- | --- | --- |
| `build/index_bg.wasm` | 1,361,027 B, 503,348 B gzip -9 | 1,373,172 B, 508,911 B gzip -9 |
| Upload (`wrangler deploy --dry-run`) | 1,375.97 KiB, gzip 510.44 KiB | 1,387.83 KiB, gzip 515.11 KiB |
| First `/api/v1/terms?q=computer`, 24 isolates | 7.41–9.88 ms, median 7.96 | 7.17–14.98 ms, median 7.85 |

The medians of the four turns: before 8.32, 8.19, 7.76, 7.89 ms; after
8.85, 7.58, 7.82, 7.85 ms. The 14.98 ms was the first isolate of the
first turn after; the other 23 were 7.17–9.16 ms. Not worse within the
noise. The Wasm grew by 12,145 B (5,563 B gzip): the new limit code and
the kit 0.3.0 statements.

**Kit 0.4.0 and the message forms** (ticket 10, 2026-12-23). Two
builds (the merge base and this branch), two turns each, each turn 6 new
isolates with only `/entry/rcha-it-000988` twice
(`CPU_PATHS="/entry/rcha-it-000988 /entry/rcha-it-000988" bash
scripts/cpu.sh 6`), load average 3.4–4.3 from other programs:

| What | Before (merge base) | After |
| --- | --- | --- |
| `build/index_bg.wasm` | 1,374,287 B, 509,254 B gzip -9 | 1,420,816 B, 525,475 B gzip -9 |
| Upload (`wrangler deploy --dry-run`) | — | 1,434.36 KiB, gzip 532.35 KiB |
| First `/entry/rcha-it-000988`, 12 isolates | 4.09–4.81 ms, median 4.22 | 4.22–4.62 ms, median 4.33 |
| The same page warm, 12 requests | 0.33–0.53 ms, median 0.39 | 0.26–0.41 ms, median 0.39 |

The ranges overlap; the entry page has one more link and no new work.
The Wasm grew by 46,529 B (16,221 B gzip): the `forms` crate, the two
message pages and the email template.
