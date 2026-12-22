---
type: Ticket
title: "08 — Remove the old stack"
description: Remove Next.js, PostgreSQL, Drizzle, WorkOS and Docker after the old site is gone, and update the documents.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["07"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T23:36:06+09:00" }
---

# 08 — Remove the old stack

Part of [the map](../map.md).

## Scope

- Remove the Next.js app, Drizzle, WorkOS, Docker and Compose files, and the settings that belong to them.
- Rewrite README, RUNBOOK, HANDOFF, PLANNING and TASKS for the new system.
- The key import tool (`cargo xtask import-keys`) and its runbook steps go too: nobody needs them after the cutover.
- The owner destroys the old site on Dokploy before this ticket (ticket 07, step 6). There is no backup, by decision of the owner.

## Done when

- [ ] No file names WorkOS, Drizzle or Dokploy, except as history
- [ ] A new contributor can run the project with the README only
