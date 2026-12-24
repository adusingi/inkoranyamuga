---
type: Ticket
title: "07 — Cutover"
description: Make the production Worker, move the domain to it with a route, check it, and monitor the CPU time for seven days.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T01:26:22+09:00" }
---

# 07 — Cutover

Part of [the map](../map.md).

## Decisions of the owner (2026-12-22, evening)

- **No key import and no backup.** The old database has two active keys, and both belong to
  the owner, who makes a new key on the new site. Steps C1 to C5 and C7 to C10 of
  `docs/RUNBOOK-CUTOVER.md` are not done; the tool stays until ticket 08.
- **No wait of seven days for the old site, and no test of the way back to it.** The owner
  destroys the old site when the CTO session says that the new one is checked.
- **`main` is not pushed before the old site is gone**, because a push to `main` can rebuild
  it. Until then only `development` goes to GitHub.

## Steps

The commands, with their checks, are in `docs/RUNBOOK-CUTOVER.md` (Part B and C6) and
`docs/RUNBOOK-CLOUDFLARE.md`.

1. Push `development`; the checks on GitHub are green.
2. Make the production D1, apply the migrations, seed, run `scripts/preflight.sh production`, deploy with `--env production`, and set the secrets with the owner (B1 to B3). The Workers Free plan permits 10 D1 databases in an account, and the account is full: one place must be free first.
3. Daily limits, tested on the preview (outcome below). Done before step 2.
4. Add the Worker route `inkoranyamuga.mobayilo.com/*` (C6). The name is already behind the Cloudflare proxy, so DNS does not change. **The DNS record must stay when the old site is gone:** the route works only for a name with a proxied record.
5. Run `scripts/smoke.sh https://inkoranyamuga.mobayilo.com`; the owner does one real sign-in, makes a key and sends one contact message on the domain.
6. Tell the owner that the old site can go. Then remove the webhook call from `deploy.yml`, tag the last Next.js commit, and push `main`.
7. Monitor the CPU time from the first day (decision of the owner, ticket 06). The site starts on the Workers Free plan, where the first request of an isolate is above the limit of 10 ms. Each day for seven days, read from the analytics of the Worker: the number of requests, the CPU time at the median and at the 99th percentile, and the requests that Cloudflare stopped for their CPU time. Tell the owner the numbers. **Any stopped request of a visitor is a reason to ask the owner for the paid plan at once.**

**Way back:** while the old site exists, delete the route. After that, `npx wrangler rollback --env production` gives an earlier version of the Worker.

- A change of the stored form needs care after the cutover: a new isolate of the old code refuses the new form, so the seed and the deploy of the new code go together. The RUNBOOK describes a safe order (for example a second current row for the new form, which the old code does not read).

## Done when

- [x] The domain serves the Worker and all checks pass
- [x] The owner confirmed one sign-in, one key and one contact message on the domain
- [ ] The CPU numbers of the first seven days are with the owner

## Outcome of step 3

Branch `feat/daily-limits` (2026-12-22). Done in the code and on the
local D1, then tested on the preview (end of this section).

- **Kit 0.3.1** for every kit crate (0.3.0 with the fix of the
  ZeptoMail token that ends with `=`). Migration
  `0004_passwordless_auth_0_3.sql` is `sql::MIGRATION_0_3` after a
  comment; `tests/schema.rs` keeps it equal to the crate and checks that
  `0003` and `0004` together give `sql::SCHEMA`. `0001` to `0003` did not
  change.
- **Sign-in:** the network digest comes from `rate_limit::NetworkKey`, so
  one network causes at most 200 sign-in emails a day.
  `LimiterUnavailable` logs `send limit: storage failed` and answers 503
  "Email unavailable"; `LimitReached` keeps the neutral answer. The
  minute limit `RATE_LIMIT_MAIL_NETWORK` now takes its network from
  `NetworkKey` and counts the same keys as before (a test pins them).
- **Keys:** `CreateMode::Replace { newest_seen }`, `Create::stored_id`,
  and `find_new` after an unknown outcome. On the local D1, two parallel
  creates of one page: one stores and shows a working key, the other
  answers 409 "Your keys changed …"; one key is active.
- **Contact:** a daily limit in D1 (`0005_contact_sends.sql`,
  `src/account/contact_limit.rs`): 10 a client, 30 a network, 200 the
  site, in one guarded insert before the send; keyed digests only. A
  reached limit is a 429 page that says so; a failed limiter sends
  nothing and answers 503 "Email is unavailable". A refused send counts.
  The cron deletes rows older than a day. Each count uses its own index
  without statistics, on SQLite (`scripts/contact_limit_test.py`) and on
  the local D1 (`e2e_accounts/daily.sh`).
- **Wrong order seen on the local D1:** without `0004` every sign-in is
  503 and nothing is sent; without `0005` every contact message is 503
  and nothing is sent. Applying the migrations fixes it without a deploy.
- **CPU:** the first `/api/v1/terms?q=computer` is not worse (median 7.96
  ms before, 7.85 ms after, 24 isolates each in four turns); the Wasm is
  1,373,172 B (508,911 B gzip -9), 12,145 B more (`ACCOUNTS.md`,
  "Measurements").

**On the preview** (CTO session, 2026-12-22): migrations `0004` and `0005` applied before the
deploy, smoke test 49 of 49. One real contact message was stored as one row of two digests
and accepted by ZeptoMail; with ten rows for the same client, the next message got the 429
page and no email was sent. The refusal of sign-in at 200 emails for one network is tested on
the local D1 only.

## Outcome of steps 4 and 5

The route `inkoranyamuga.mobayilo.com/*` was added on 2026-12-23 at 00:09 (Asia/Tokyo). Since then
the domain serves the Worker.

- `scripts/smoke.sh https://inkoranyamuga.mobayilo.com`: 49 of 49 checks pass.
- After the switch, 200 requests in two runs all got their answer from the Worker.
- The pages at 390 and 1440 pixels have no problem. The browser refuses one script that Cloudflare
  adds for its visitor statistics, because the content security policy does not permit it.
- The owner did one sign-in, made one key and sent one contact message on the domain. All three
  worked.

## Outcome of step 6

The owner confirmed on 2026-12-23 that the old site is gone. The domain still serves the Worker, and
the DNS record stayed. The workflow `deploy.yml` is removed (its only work was the call to
the old server), the tag `nextjs-final` names the last version of the Next.js app, and `main` has
the Rust code, with green checks.

## CPU numbers (step 7)

From the analytics of Cloudflare. "Stopped" is every request with a status other than `success`.

| Period (Asia/Tokyo) | Requests | Median | 99th percentile | Stopped |
| --- | --- | --- | --- | --- |
| 2026-12-23, 00:09 to 00:20 | 540 | 0.95 ms | 37.98 ms | 0 |
| 2026-12-23, 00:09 to 01:53 | 710 | 0.97 ms | 55.22 ms | 0 |
| 2026-12-23, 00:09 to 09:48 | 842 | 1.06 ms | 58.71 ms | 0 |
| 2026-12-23, 00:09 to 11:50 | 945 | 1.14 ms | 61.98 ms | 0 |
| 2026-12-23, 00:09 to 2026-12-24, 14:16 | 6,328 | 1.06 ms | 55.22 ms | 0 |
| 2026-12-23, 00:09 to 2026-12-25, 01:26 | 9,724 | 1.02 ms | 50.53 ms | 0 |

Most requests of these periods are the checks of the CTO session. The 99th percentile is above
the limit of 10 ms, as the preview showed (first request of an isolate); Cloudflare stopped none.
