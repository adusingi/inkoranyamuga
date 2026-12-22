---
type: Ticket
title: "07 — Cutover with a way back"
description: Move the domain to the Worker with a route, and keep the old site ready for seven days.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T23:25:11+09:00" }
---

# 07 — Cutover with a way back

Part of [the map](../map.md).

## Steps

Each step needs the yes of the owner.

The commands, with their checks and the machine of each one, are in
`docs/RUNBOOK-CUTOVER.md` (Parts B and C) and `docs/RUNBOOK-CLOUDFLARE.md` (preview, Part A).

1. **Before any push to `main`:** remove the Dokploy webhook call from `deploy.yml`, check that Dokploy has no other automatic deploy, and tag the last Next.js commit. Today each push to `main` rebuilds the old site.
2. Make the production D1, apply the migrations, seed, run `scripts/preflight.sh production`, deploy with `--env production` and set the secrets (RUNBOOK-CUTOVER B1–B3). The production Worker has no route and no `workers.dev` address, so nobody reaches it yet.
3. **Before the route goes live:** the daily limits (`docs/RUNBOOK-ACCOUNTS.md`, "Daily limits"; second review of ticket 05, N1). Update to version 0.3.0 of the shared crates with its D1 migration: 200 sign-in emails a day for one network, and the guarded replace of a key. Add a daily limit for contact messages. Test both on the preview. A rule in the Cloudflare zone is not used: the Free plan cannot express it.
4. Import the first export of the keys: the count of keys in D1 is `0` first, the export goes over `ssh` into a file on the computer, `cargo xtask import-keys` writes the import and its check file, and the check shows no failed row (RUNBOOK-CUTOVER C1–C5).
5. Add the Worker route `inkoranyamuga.mobayilo.com/*` (C6). The name is already behind the Cloudflare proxy, so DNS does not change.
6. Directly after the route: the second export, its new keys and its revokes (`import-keys --revokes`), each with its check, then delete the files (C7–C10). Until C9 is done, a key that a user revoked on the old site after the first export still works on the Worker; doing C7–C9 at once keeps this to a few minutes.
7. Run `scripts/smoke.sh https://inkoranyamuga.mobayilo.com` and one real sign-in on the domain. The comparison with the old site (`scripts/compare.py`) is part of ticket 06: it runs against the preview before step 5 (RUNBOOK-CLOUDFLARE A11), because after the switch the domain no longer reaches the old site.

8. Monitor the CPU time from the first day (decision of the owner, ticket 06). The site starts on the Workers Free plan, where the first request of an isolate is above the limit of 10 ms. Each day for seven days, read from the analytics of the Worker: the number of requests, the CPU time at the median and at the 99th percentile, and the requests that Cloudflare stopped for their CPU time. Tell the owner the numbers. **Any stopped request of a visitor is a reason to ask the owner for the paid plan at once.**

**Way back:** delete the route. Traffic returns to Dokploy. A key made after the switch does not exist on the old site, and a key revoked in the Worker after the switch still works on the old site.

- A change of the stored form needs care after the cutover: a new isolate of the old code refuses the new form, so the seed and the deploy of the new code go together. The RUNBOOK describes a safe order (for example a second current row for the new form, which the old code does not read).

## Done when

- [ ] The domain serves the Worker and all checks pass
- [ ] The way back was tested once
- [ ] The CPU numbers of the first seven days are with the owner

## Outcome of step 3

Branch `feat/daily-limits` (2026-12-22). Done in the code and on the
local D1; **not yet tested on the preview** (that needs the owner's yes
and a login: migrate, then deploy, as in `docs/RUNBOOK-CLOUDFLARE.md`,
"A new migration").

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

Still open in step 3: the test of both limits on the preview.

