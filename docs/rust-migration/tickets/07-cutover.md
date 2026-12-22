---
type: Ticket
title: "07 — Cutover with a way back"
description: Move the domain to the Worker with a route, and keep the old site ready for seven days.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["06"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T09:51:11+09:00" }
---

# 07 — Cutover with a way back

Part of [the map](../map.md).

## Steps

Each step needs the yes of the owner.

1. **Before any push to `main`:** remove the Dokploy webhook call from `deploy.yml`, check that Dokploy has no other automatic deploy, and tag the last Next.js commit. Today each push to `main` rebuilds the old site.
2. Deploy the production Worker and its D1. Import a fresh export of the keys.
3. Add the Worker route `inkoranyamuga.mobayilo.com/*`. The name is already behind the Cloudflare proxy, so DNS does not change.
4. Run the comparison, the agent smoke tests and one real sign-in on the domain.

**Way back:** delete the route. Traffic returns to Dokploy. A key made after the switch does not exist on the old site.

## Done when

- [ ] The domain serves the Worker and all checks pass
- [ ] The way back was tested once
