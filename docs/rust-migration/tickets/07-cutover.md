---
type: Ticket
title: "07 — Cutover with a way back"
description: Move the domain to the Worker with a route, and keep the old site ready for seven days.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T16:30:00+09:00" }
---

# 07 — Cutover with a way back

Part of [the map](../map.md).

## Steps

Each step needs the yes of the owner.

1. **Before any push to `main`:** remove the Dokploy webhook call from `deploy.yml`, check that Dokploy has no other automatic deploy, and tag the last Next.js commit. Today each push to `main` rebuilds the old site.
2. Deploy the production Worker and its D1. Import a fresh export of the keys, with the count check of `docs/RUNBOOK-ACCOUNTS.md`.
3. **Before the route goes live:** add a Cloudflare rate limiting rule in the zone on `POST /sign-in` and `POST /contact`, counted by IP, as a second wall in front of the Worker's own mail limits (`docs/RUNBOOK-ACCOUNTS.md`, review of ticket 05, M1).
4. Add the Worker route `inkoranyamuga.mobayilo.com/*`. The name is already behind the Cloudflare proxy, so DNS does not change.
5. Run the comparison, the agent smoke tests and one real sign-in on the domain.

**Way back:** delete the route. Traffic returns to Dokploy. A key made after the switch does not exist on the old site.

- A change of the stored form needs care after the cutover: a new isolate of the old code refuses the new form, so the seed and the deploy of the new code go together. The RUNBOOK describes a safe order (for example a second current row for the new form, which the old code does not read).

## Done when

- [ ] The domain serves the Worker and all checks pass
- [ ] The way back was tested once
