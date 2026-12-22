---
type: Review
title: "Security review of ticket 05 — accounts, API keys, key import, contact form"
description: Adversarial review of the branch feat/accounts of ink-worker (sign-in by code and link, sessions, self-service API keys, the import of old keys, the contact form), with probes run against a local Worker, Mailpit and real SQLite, the host duties of the kit v0.2.0 checked one by one, and a verdict.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T15:57:18+09:00" }
---

# Security review of ticket 05 — accounts, API keys, key import, contact form

Scope: `git diff development...HEAD` of `feat/accounts` (head `122e77c`).
Method: I read the code, the ticket, the map, `ACCOUNTS.md` and the READMEs of
the kit crates (`passwordless-auth`, `passwordless-email`, `mail-delivery`,
`api-tokens`, `rate-limit`, tag v0.2.0). I ran `scripts/e2e.sh` (74/74) and
`E2E_SERVE=1 scripts/e2e-accounts.sh` (86/86) on my own ports, then my own
probes with curl against that Worker (`wrangler dev --local-protocol https`,
local D1, real Mailpit). I ran the import tool on a poisoned export and
applied its SQL to real SQLite 3.54 and to `wrangler d1 execute --local`.
All mail went to the local Mailpit. All addresses were made-up
`example.org` addresses and documentation IP ranges.

## Summary

No Critical or High finding. Nobody can sign in as another person, use
another person's session, or list, make or revoke the keys of another
account through this code. One Medium: the sign-in and contact limits
count one IPv6 /64 as one client, and nothing limits a /48, so one
attacker can make the site send a large volume of mail through the shared
sender. Four Low findings.

## Findings

### M1 — Medium: no limit per IPv6 /48 (or WAF rule) in front of `/sign-in` and `/contact`

- **Where:** `crates/ink-worker/src/caller.rs:49` and `:53` (the levels
  `CONTACT` and `SIGN_IN`), `crates/ink-worker/src/caller.rs:224`
  (`client_at` uses `ClientKey::from_address`, which keys an IPv6 client by
  its /64), `crates/ink-worker/wrangler.jsonc` (`ratelimits`), and
  `docs/RUNBOOK.md` (no WAF rule). No later ticket of the map plans one.
- **Kit duty:** `passwordless-auth` README, "What the host must do itself"
  and risk 4: "Put a rate limit per client in front of the sign-in route
  (for example a Cloudflare rate limiting rule per IP and per IPv6 /48)".
  `rate-limit` README: "Put a Cloudflare rate limiting rule (WAF) in front
  of the Worker".
- **Attack:**
  1. The attacker has an IPv6 /48 (cheap at many hosts): 65,536 /64s.
  2. For each target address, he sends `POST /sign-in` from new /64s.
     `RATE_LIMIT_SIGN_IN` (10 a minute) and the kit per-client limits (10 an
     hour, 50 a day) count each /64 apart.
  3. Each target address gets up to 50 emails a day (the kit cap per
     address). There is no cap for the whole app, so with K target
     addresses the site sends up to 50·K emails a day, all from
     `noreply@mobayilo.com`, the sender that all products share. The bill
     and the sender reputation of every product suffer. The same works for
     `/contact` (5 a minute per /64) against `CONTACT_EMAIL`.
- **Seen:** `.wrangler/probe05/p4.sh`: 15 `POST /sign-in` for one address,
  from `2001:db8:77:1::1` to `2001:db8:77:15::1` (one /48), in a few
  seconds. All 15 were sent: 15 `Set-Cookie` of the pending cookie, and
  Mailpit holds 15 messages to that address.
- **Smallest fix:** add a Cloudflare rate limiting rule (WAF) on `POST
  /sign-in` and `POST /contact`, per IP and per IPv6 /48, and write it in
  the RUNBOOK and the deploy ticket as a step that must be done before the
  go-live. Alternative in code: a second Workers binding for these two
  routes, keyed by the /48 of the client.

### L1 — Low: the 429 and 500 pages of `/sign-in/link?id=…&token=…` send the full link URL as `Referer`

- **Where:** `crates/ink-worker/src/account_glue/mod.rs:120`–`128` (the site
  limit gives `pages::too_many`) and `:134` (a missing `PUBLIC_ORIGIN`
  gives `server_error`). Both pages use the default
  `Referrer-Policy: strict-origin-when-cross-origin`, not the
  `strict-origin` of the other sign-in pages.
- **Attack:**
  1. A user opens a sign-in link while the client is over the site limit
     (300 a minute, for example a classroom behind one IPv4 address).
  2. The 429 page loads `/assets/css/base.css?v=…` and two fonts from the
     same origin. Under `strict-origin-when-cross-origin`, the browser sends
     `Referer: https://<site>/sign-in/link?id=…&token=…` with them.
  3. Any log of the zone that keeps the referrer (for example the
     `ClientRequestReferer` field of Logpush) now has a link token that
     works until it expires (10 minutes, one use after the confirm click).
- **Seen:** `.wrangler/probe05/p3.sh`: after 305 requests from one client,
  `GET /sign-in/link?<valid query>` gave `429`,
  `referrer-policy: strict-origin-when-cross-origin`, and the body links
  `/assets/css/base.css?v=9574f2a5` and two `.woff2` fonts. The `Referer`
  of the asset requests was not captured: reasoned from the policy.
- **Smallest fix:** in `handle`, use `strict-origin` (or `no-referrer`) on
  every answer of the account paths, also the 429, 500 and 405 pages; for
  example set the header in `respond` for every account route.

### L2 — Low: `last_used_at` is written for a request that the agent surface refuses

- **Where:** `crates/ink-worker/src/caller.rs:170` (`store.used(&token)` in
  `surface`, right after `admit`). The registry refuses the request after
  that (foreign `Origin`, unknown path).
- **Attack:** someone who holds a key (or the owner's own client)
  sends it with a request that does nothing: a `POST /mcp` with a foreign
  `Origin`, or `GET /api/v1/<unknown>`. The key list then shows "Last
  used" now. The owner reads it as real use of the API (or does not see
  that a leaked key is only being tested), and the "at most once an hour"
  write budget is used by refused requests.
- **Seen:** `.wrangler/probe05/p2.sh` and `p3.sh`: a new key with
  `last_used_at` = NULL; `POST /mcp` with `Origin: https://evil.example`
  answered `403` ("Origin https://evil.example is not allowed"); 2 s later
  `last_used_at` was set. A `GET /api/v1/nothing-here` (`404`) also set it.
  The legacy routes and a rate-limited request do not touch: correct.
- **Smallest fix:** call `store.used` only when `REGISTRY.handle` gave a
  success answer (for example return the `ActiveToken` from
  `caller::surface` and touch in `surface::serve` after a 2xx answer).

### L3 — Low: a user cannot end the other sessions of the account

- **Where:** `crates/ink-worker/src/account_glue/session.rs:101`
  (`sign_out` retires only the session of this browser); there is no
  "sign out everywhere" (`sql::retire_principal_sessions`).
- **Attack:** a sign-in link leaks (forwarding, a shared mailbox, a mail
  scanner log; kit risk 5) or a session cookie is stolen. The holder keeps
  a session for 30 days. He can make a key (which revokes the owner's key,
  `CreateMode::Replace`) and revoke keys. The owner sees the new key in the
  list but has no button that ends the other session; only a change of
  `AUTH_MASTER_KEY` does not help (sessions are not keyed by it). The
  `passwordless-auth` README names "Sign out everywhere" as the answer to
  a stolen link.
- **Seen:** reasoned, not run. Related fact seen: after a new sign-in in
  the same browser, the copy of the old session cookie still opens the key
  page (`p2.sh`: `200`, signed in).
- **Smallest fix:** a second button "Sign out everywhere" on the key page
  (same-origin and CSRF checks), which runs
  `sql::retire_principal_sessions(APP, principal)` as one batch.

### L4 — Low: the import report cannot show a key that the database did not take

- **Where:** `xtask/src/import.rs:58`–`60` ("N statements written") and the
  statement `… ON CONFLICT(digest) DO NOTHING RETURNING id`.
- **Kit duty:** `api-tokens` README, risk 5: "An import of a digest that is
  already stored for another app or principal changes nothing and moves
  nothing; the job sees 'no row' and must report it."
- **Attack / failure:** a first run with an error (for example the wrong
  export, or a row with another address spelling), then a corrected run:
  the digest is already stored under the first principal, the second
  statement does nothing, and the report still says "N statements
  written". `wrangler d1 execute --file` prints only a total. The key stays
  with the wrong principal, and nobody sees it.
- **Seen:** the second run of the e2e (and my run on `wrangler d1`) changed
  nothing, as designed; the "no row" case is not reported anywhere.
  The silent case itself is reasoned, not run.
- **Smallest fix:** in the RUNBOOK, after the execute, run one check query:
  the count of `api_tokens` rows of the app must equal "statements
  written" (on a first import), else stop. Or let the xtask write a check
  statement that compares the counts.

## Wishes (not findings)

- `POST /sign-in` that a kit limit refuses answers the same `303` and page,
  but without `Set-Cookie` (`account_glue/sign_in.rs:121`; seen: 4th request
  for one address from one client). A caller learns only that its own
  limits are reached, not whether an account exists.
- `mail-delivery` asks for a durable record of each message id. The contact
  form makes a random id (`account_glue/contact.rs:68`) and keeps none. The
  form never resends by itself and says "maybe sent", so the duty's goal
  holds; a record would only help support.
- `ContactForm` derives `Debug` with the visitor's name, address and text
  (`account/contact.rs:21`). Nothing logs it today.
- A key name can hold a bidi override (U+202E) or a zero-width space (seen
  in the import; the web form takes the same `api_tokens::check::name`
  rule). Only the owner sees the name.
- A missing `PUBLIC_ORIGIN` now gives the 500 page on every page, also `/`
  (`glue.rs:134`). It fails closed, but one forgotten variable takes the
  whole site down; a deploy check would catch it.
- The RUNBOOK names Workers Logs as off; it could also say that
  `wrangler tail` and a Logpush job with the request URL or referrer show
  link tokens (kit README, "No link token in logs").
- The import counts refused rows only. The old row `id` of each refused
  row is not personal data and would let the owner give those users new
  keys.

## Attacked without success

- **Sign in as another person:** the code works only with the pending
  cookie of the asking browser (e2e and my probes: `400` from another
  jar); a link needs the confirm nonce cookie of the same browser (`400`
  without it); `next` takes only `/get-api-key` (`//evil.example` → the
  list value).
- **Login CSRF and session fixation:** a cross-site or same-site
  (subdomain) `POST` is `403` (`Origin: https://evil.localhost:8794`,
  `Sec-Fetch-Site: same-site`); `Origin: null`, no headers, and an upper-case
  origin are `403`. Cookies are `__Host-`; sign-in always makes a new token.
  A `GET` of the link never signs in; `HEAD` of the link stores no nonce and
  sets no cookie (the kit refuses `HEAD`). The confirm page has
  `frame-ancestors 'none'` and `X-Frame-Options: DENY`.
- **Use or fix a session of another person:** a CSRF value of another
  session is `403`; a duplicate cookie or field refuses the request
  (`form::cookie`, `form::fields`; a duplicate `email` field: `400`).
- **Keys of another account:** list and revoke use the principal of the
  session only; a revoke of another account's id is `404` and the key still
  works (e2e). A revoked key is `401` on the legacy routes and the surface.
- **Reload guard:** a create posted again makes nothing (`409`); the known
  race of two equal creates is documented in `ACCOUNTS.md` and ends with
  one active key.
- **Import:** a poisoned export of 29 rows (SQL text `x'); DROP TABLE
  api_tokens; --`, `;`, `/*`, `--`, `$$`, single and double quotes, `\`,
  `BEGIN; END;`, line break, tab, U+2028, U+202E, U+200B, emoji, 101-byte
  name, addresses with `'`, `+`, a Kelvin sign, a dotless-I domain,
  quotes, `;DROP`, a trailing line break, a trailing dot, `..`) gave 23
  statements, 6 refused as "not an account address", 3 default names. Real
  SQLite and `wrangler d1 execute --local --file` stored exactly 23 rows
  with the names unchanged; a second run changed nothing. NUL cannot
  appear: PostgreSQL text holds no NUL and `\copy` CSV cannot hold one. The
  Kelvin sign maps to `k` in Rust `to_lowercase`; the old Next.js code used
  JavaScript `toLowerCase`, which maps it the same way, so the owner does
  not change. Plus addresses stay as typed, on both sides.
- **Mail header and HTML injection:** the subject cleaner and the reply-to
  check held (e2e: `Bob\r\nBcc:` stays one subject line, no extra
  recipient; an address with a line break is refused). The HTML part is
  escaped by askama, no `|safe`. `?email=` on `/contact` is escaped
  (`&#34;&#62;&#60;script…`).
- **Enumeration:** sign-in has no account state; every valid address gets
  the same `303` and page. Only the kit limit state changes the
  `Set-Cookie` (wish list).
- **Bodies and methods:** chunked body without `Content-Length` → `413`; a
  5,000-byte form → `413`; a body that is not UTF-8 → `400`; `PUT`,
  `OPTIONS`, `PATCH`, `DELETE` on `/sign-in` → `405` with
  `Allow: GET, HEAD, POST` and `no-store`; `GET /sign-out` → `405 Allow:
  POST`; `HEAD /get-api-key` → `200 no-store`, no body.
- **Cache and CSP:** every account answer I saw is `no-store` (303, 403,
  405, 413, 429, 500, pages). The CSP allows no inline script; `confirm.js`
  is a file of the site.
- **Logs and secrets:** the e2e searched the Worker log for keys, tokens,
  codes, addresses and query strings: none. `console_error!` calls name a
  step only. Workers Logs are off.
- **Settings:** Mailpit in production is refused (missing `APP_DEPLOYMENT`
  is production); no mail provider gives `503` and stores nothing; a
  missing `AUTH_MASTER_KEY` or `PUBLIC_ORIGIN` gives `500` with the name in
  the log.
- **Cron:** `__scheduled` runs `sql::prune` as one batch (e2e `200`).

## Host duties of the kit

| Crate | Duty | Done |
| --- | --- | --- |
| passwordless-auth | Master key from a secret, 32 bytes, one per app | yes |
| passwordless-auth | Normalize the address (trim, lower case) and the client (`CF-Connecting-IP`, IPv6 /64) | yes |
| passwordless-auth | Same-origin check on every form | yes |
| passwordless-auth | Issue batch with `SendSubject` and the previous pending digest; `decide` with `with_code` | yes |
| passwordless-auth | Secrets only from `Send`; pending cookie set; nothing sent on `Refuse`; same message | yes |
| passwordless-auth | Code reservation as one statement; clock read after it | yes |
| passwordless-auth | Confirm page: real method, raw query; never signs in on `GET`; neutral page | yes |
| passwordless-auth | Confirm page headers `no-referrer`, `no-store`, `frame-ancestors 'none'` | yes, with `strict-origin` instead of `no-referrer` (documented reason); not on the 429/500 pages (L1) |
| passwordless-auth | Confirm button disabled until a user action or 500 ms; no script submits | yes |
| passwordless-auth | Confirm `POST`: body limit 4 KiB before read, raw body and `Cookie`, `clear_cookie` | yes |
| passwordless-auth | Redeem as one batch; success only with one claim row | yes |
| passwordless-auth | Session check and `csrf_matches` | yes |
| passwordless-auth | Sign-out retires, never deletes; cookie cleared | yes ("sign out everywhere" missing, L3) |
| passwordless-auth | Housekeeping `prune` from a cron | yes |
| passwordless-auth | No link token in logs (Workers Logs off, Logpush, `wrangler tail`) | yes for Workers Logs; Logpush and `tail` not documented (wish) |
| passwordless-auth | Rate limit per client in front, per IP and per IPv6 /48 | no (M1) |
| passwordless-email | Trusted origin and brand; link-only exactly without a code; lifetime from the issue | yes |
| mail-delivery | Deployment declared in code; only `development` is development | yes |
| mail-delivery | Send with no redirect, bounded answer, whole answer to `classify` | yes |
| mail-delivery | Never resend after `Unknown` | yes |
| mail-delivery | Durable record of each message id | partly: sign-in has the challenge row; contact none (wish) |
| mail-delivery | Lower-case and trim the recipient and reply-to; never log the request | yes |
| mail-delivery | A trusted sender name | yes (`wrangler.jsonc`) |
| api-tokens | Owner authenticated; same-origin and CSRF on create and revoke; principal from the session | yes |
| api-tokens | One canonical principal everywhere, also in the import | yes |
| api-tokens | Create batch as one batch; unknown outcome: never shown, never retried | yes |
| api-tokens | Show once, `no-store` | yes |
| api-tokens | Touch at most once an hour, after the reply | yes (also for refused surface requests, L2) |
| api-tokens | Import only active rows of the exact shape; stop changes in the old system | yes |
| api-tokens | Report an import row that the database did not take | no (L4) |
| api-tokens | Rate limit per client and per token; one parser for limit and auth | yes |
| api-tokens | Log no token, header or digest | yes |
| rate-limit | `CF-Connecting-IP` only | yes |
| rate-limit | Each `Level` equal to its binding, own namespace | yes (`tests/schema.rs`) |
| rate-limit | `OnFailure` chosen per level | yes (`Refuse` for sign-in and contact) |
| rate-limit | A WAF rule in front of the Worker | no (M1) |

## Not checked

- A deployed Worker: the real `CF-Connecting-IP`, the per-location counts of
  the rate-limit binding, Logpush and edge logs, and the real `Referer` of
  the asset requests in L1.
- ZeptoMail: how it treats reply-to, and whether it refuses some recipients
  at once (a `503` for a suppressed address would show that the address
  bounced before).
- Timing differences of the send step (no account state exists to leak).
- A compressed request body (`Content-Encoding: gzip`) and how the runtime
  reads it.
- Cookie tossing from a sibling subdomain with a nameless cookie: browsers
  now block a nameless cookie whose value starts with `__Host-`; not tested
  in a browser. The domain and its subdomains are not known yet.
- Browser behaviour (double-click tricks, back-forward cache of the page
  with the new key): only the existing browser tests cover the confirm
  button.
- The kit code itself, which was reviewed before.

## Verdict

**Merge after fixes.** Before the go-live, fix M1 (a /48 limit or WAF rule
for `POST /sign-in` and `POST /contact`, written in the RUNBOOK and the
deploy ticket). L1 to L4 are small and can go in the same change or in a
dated follow-up in `docs/TASKS.md`.
