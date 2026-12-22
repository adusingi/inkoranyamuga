---
type: Ticket
title: "07 — Cutover with a way back"
description: Move the domain to the Worker with a route, and keep the old site ready for seven days.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T18:06:47+09:00" }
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
