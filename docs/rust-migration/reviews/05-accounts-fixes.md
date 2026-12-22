---
type: Review
title: "Second security review of ticket 05 — the fixes of M1 and L1 to L4"
description: Adversarial re-check of the review fixes on feat/accounts of ink-worker (the IPv6 /48 mail limit, the answer rules of the account paths, "used" after 2xx, sign out everywhere, the import count check, the copy button, GET /contact in the account handler), with probes against a local Worker, Mailpit and local D1, and a verdict.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T16:45:00+09:00" }
---

# Second security review of ticket 05 — the review fixes

Scope: `git diff bd1dbfe..HEAD` of `feat/accounts` (head `71ca232`), the
code around it, `crates/ink-worker/ACCOUNTS.md`, `docs/RUNBOOK-ACCOUNTS.md`,
and the kit crates at tag v0.2.0 (`passwordless-auth`, `api-tokens`,
`rate-limit`, `mail-delivery`).

Method: `scripts/e2e.sh` (74/74 passed), then
`E2E_SERVE=1 bash scripts/e2e-accounts.sh` (100/100 passed) on my own ports.
Then my own curl probes against that Worker, the three new browser tests
against it (3/3 passed), one own Playwright probe (back button and
`Referer`), a copy of `network()` and `ClientKey::from_address` run on
edge addresses, and the import with made-up rows on a fresh local D1.
`cargo test --workspace`: 225 passed, 0 failed; `cargo clippy --workspace
--all-targets`: no warning. All addresses were `example.org` and
documentation IP ranges; all mail went to the local Mailpit. I stopped
the Worker and Mailpit after the probes and deleted my temporary files.

## Old findings

| Id | Closed | What I saw |
| --- | --- | --- |
| M1 — no /48 limit on `/sign-in` and `/contact` | **Yes, as the first review asked** (residual: N1) | 31 `POST /sign-in` from 31 different /64s of one /48 in one minute: 30 × `303`, the 31st `429` (`Retry-After: 60`, `no-store`, `strict-origin`). An upper-case form of the same /48 (`2001:DB8:A5:FFFF::9`) also `429`. Another /48, an IPv4 and an IPv4-mapped address still `303`. After 30 sign-ins from one /48, a valid `POST /contact` from a new /64 of it: `429` (both routes share the budget). Bindings 2035, 2036, 2037 are separate namespaces, so the client key and the network key never meet in one counter, even when their text is equal (`client:2001:db8:77::/64` is both the /64 key of `2001:db8:77:0::/64` and the /48 key). |
| L1 — 429/500 pages of the link URL with the default referrer policy | **Yes** | After 305 requests from one client, `GET /sign-in/link?id=…&token=…`: `429`, `referrer-policy: strict-origin`, `no-store`. `PUT` on the same URL: `405`, same headers. The browser test "the 429 page of a link address sends no Referer with a query string" passed against my Worker. `finish` runs in `respond`, and every return of `handle` goes through `respond`. |
| L2 — "last used" written for a refused request | **Yes** | One new key for each case, then `last_used_at` read from D1: `POST /mcp` with a foreign `Origin` → 403, not marked; `GET /api/v1/nothing-here` → 404, not marked; `/api/terms/<unknown id>` → 404, not marked; a JSON-RPC batch → 400, not marked; `HEAD /api/v1/terms` → 405, not marked; bad `limit` → 400, not marked. Marked: legacy search 200, legacy `HEAD` 200, `/llms.txt` 200, and also a JSON-RPC unknown method (200), a tool error (200) and a notification (202). No route answers 304. See the notes. |
| L3 — no "sign out everywhere" | **Yes** | Two browsers A and B of one account, X of another account. Refused, nothing changed: cross-site `Origin` (403), `Sec-Fetch-Site: same-site` (403), a wrong CSRF value (403), the CSRF value of X with the cookie of B (403), `scope=Everywhere`, `scope=all`, `scope` twice, `scope=everywhere%00` (all 400). Then `scope=everywhere` from B: 200, `no-store`, the session cookie cleared; A and B signed out, X still signed in; 0 live sessions of the account in D1; an open code from a third browser: 400; a link whose confirm page was open before: the confirm `POST` gives 400, and the link then shows "no longer works". A redeem and a sign-out-everywhere sent at the same time: no live session after. Keys are not touched, as the page says. |
| L4 — the import cannot show a row that D1 did not take | **Yes for the case of the review** (caveat: N2) | Made-up export of 6 rows (two rows with the same hash and different addresses, an upper-case hash, a revoked row, an address with upper case and a space). Report: "6 rows read, 4 statements written", 1 refused (not a 64-digit hash), 1 refused (revoked). On a fresh local D1, the count query of the runbook gave `keys = 3`: the check finds the skipped duplicate. The file was `-rw-------`. |

## New findings

### N1 — Low: the /48 level limits the rate, not the volume; one /48 can still send about 43,000 mails a day, and two /64s can block a shared /48

- **Where:** `crates/ink-worker/src/mail_limits.rs:30` (`MAIL_NETWORK`, 30
  a minute); `crates/ink-worker/ACCOUNTS.md`, "Mail limits" (says that one
  client cannot use up the budget of its network, and gives no daily
  number); `docs/RUNBOOK-ACCOUNTS.md`, "A second wall" ("The owner *can*
  add"), while `docs/rust-migration/tickets/07-cutover.md` step 3 makes
  the zone rule a required step.
- **Steps (reasoned from the seen limit):**
  1. An attacker takes one IPv6 /48 (free tunnel brokers give one per
     account).
  2. He sends 30 `POST /sign-in` a minute, each from a new /64, to a list
     of made-up or real addresses (at most 50 a day for each address, the
     kit cap). 30 × 1,440 = 43,200 mails a day from the shared sender, per
     /48. The Workers rate-limit binding counts per location, so the real
     number can be higher. Kit risk 2 also applies: 1,800 code mails an
     hour use up the app code ration (1,000 an hour), so every user gets
     link-only mails while it runs.
  3. The other direction: 2 clients (/64s) of a shared /48 (a cloud
     provider, a mobile network) can keep the budget of all users of that
     /48 used up (15 a minute each), so they cannot sign in or send the
     contact form.
- **Seen / reasoned:** the 30-a-minute cap per /48 and the shared budget
  were seen; the daily volume and the lockout are reasoned from them.
- **Why only Low:** this is the fix that the first review asked for, and
  it cuts the volume of one /48 by more than 2,000 times. The remaining
  risk is the one that the kit README accepts (risk 4), but this repo does
  not write it down.
- **Smallest fix:** write both numbers (about 43,000 mails a day per /48;
  a /48 can be blocked by two /64s) in `ACCOUNTS.md` as accepted risks,
  and make the RUNBOOK say "must", as ticket 07 does. A real cap needs a
  daily count (for example `passwordless_sends` per /48 per day, or a cap
  for the whole app) in a later ticket.

### N2 — Low: the import count check can pass with a skipped row, and it gives no way to find that row

- **Where:** `docs/RUNBOOK-ACCOUNTS.md:41` and `:59`–`63`.
- **Steps (reasoned):**
  1. The Worker is deployed (ticket 07 step 2). Someone makes one key in
     the Worker before the import, for example the owner who checks the
     deploy, or a visitor on the `workers.dev` address.
  2. The export holds one row whose digest D1 does not take (the case of
     L4).
  3. The count is (written − 1) + 1 = "statements written": the check
     passes, and the key stays with the wrong address or is not imported.
  4. When the check does fail, "Find the row before the switch" has no
     command. The report holds counts only, so a tired operator does not
     know where to look.
- **Seen:** the check finds the skip when the table is empty before the
  import (table above). The masked case is reasoned.
- **Smallest fix:** add one step before the execute: the same count query
  must give `0`, else stop. For the search, give a query, for example one
  that lists the `key_prefix` values of the file that have no row with
  the same hint and principal. Or let `import-keys` write a second file
  with one `SELECT` for each row that checks its digest and principal.

### N3 — Low: the runbook mixes two machines and does not say how to stop key changes in the old app; a key revoked in the old app after the export stays active

- **Where:** `docs/RUNBOOK-ACCOUNTS.md:41`–`57`;
  `docs/rust-migration/tickets/07-cutover.md:20`–`22` (the import in step
  2, the route in step 4).
- **Steps (reasoned):**
  1. The runbook block runs `docker exec … psql` (on the production
     server) and `cargo xtask` and `npx wrangler` (on a machine with the
     repository) as one block. It has no step that copies the CSV from one
     to the other, so the operator must find a way (and may copy hashes and
     addresses to an insecure place).
  2. "After key changes in the old app have stopped" has no instruction.
     Between the export (step 2) and the route (step 4), the old site
     stays live. A user who revokes a leaked key there in that time keeps
     an active key in the Worker. A key that a user makes there is lost.
- **Smallest fix:** name the machine of each command, and add a copy step
  (for example `scp` into a `0700` folder, then delete the CSV on the
  server). Add one concrete freeze step, for example a zone rule that
  blocks the key routes of the old app from the export until the route.
  Or do a second export of `revoked_at` after the switch and revoke those
  keys in D1.

## Notes (not findings)

- **"Used" means "2xx".** A JSON-RPC error with HTTP 200 (unknown method,
  unknown tool) and a notification with 202 mark the key as used. The
  key was valid and the surface accepted the request, so this is
  acceptable. `ACCOUNTS.md` could say it.
- **`network()` and `ClientKey`.** `network()` trims spaces and
  `ClientKey::from_address` does not. Text that is not an address, an
  address with a zone id (`fe80::1%eth0`), `[…]`, `01.2.3.4` and a missing
  header all go to the one shared key, at both levels (seen: requests
  without `CF-Connecting-IP` got `429` after 10). Cloudflare always sends
  a clean address, so this has no effect in production. 6to4
  (`2002:AABB:CCDD::/48`) maps to one IPv4, which is correct. The NAT64
  prefix and Teredo put many hosts in one /48, but Cloudflare does not show
  these as client addresses.
- **`Debug` of old types.** `pages::PageReply` (`pages/mod.rs:99`) derives
  `Debug`, and its body holds the new key on the key page. `PageRequest`
  (`:86`) holds the query string. Nothing formats them today.
  `ContactForm`, `Import` and `Caller` are now correct; `Call`, `Answer`
  and `Session` have no `Debug`; `ActiveToken` has none in the kit.
- **Dead code.** `pages::route` still maps `/contact` to `Page::Contact`
  (`pages/mod.rs:122`, `render.rs:199`), but the account handler now takes
  every method of `/contact` first.
- **`GET /contact`.** `200`, `no-store`, `strict-origin`. An unknown query
  field does not appear in the page. `email` is escaped
  (`&#34;&#62;&#60;script…`). The canonical link has no query.
  `HEAD`: no body. `/contact/` and `/Contact`: `404`. `DELETE`: `405`
  with `Allow`.
- **The new key and the copy button.** The key is two times in the source
  of the `POST` answer (field and `data-copy-text`). The answer is
  `no-store` and `strict-origin`. Headless Chromium, after a click on "API
  Docs" and Back: `ERR_CACHE_MISS` (the form resubmit prompt), no key
  shown. Every `Referer` of the page was the bare origin. `ui.js` only
  writes the text to the clipboard.
- **Logs.** The Worker log of the served run held no key, token, address,
  CSRF value or query string, also not my probe values.

## Not checked

- A deployed Worker: the real `CF-Connecting-IP`, the counts of the
  rate-limit binding at each location, and the zone rule itself.
- `wrangler d1 execute --remote --file`: whether a partial failure is
  rolled back.
- Back-forward cache in Firefox and Safari, and in Chromium with the
  "bfcache for no-store pages" feature on. I tested headless Chromium
  only.
- The old Postgres schema (`timestamp` against `timestamptz` for
  `created_at`). The `SHOW timezone` rule covers both.
- The kit code itself.

## Verdict

**Merge.** M1 and L1 to L4 are closed, and the fixes did not break
anything that I found. N1 to N3 are Low. N2 and N3 are runbook steps for
the cutover: fix them in ticket 07 (or as a dated follow-up in
`docs/TASKS.md`) before the import runs on production data.
