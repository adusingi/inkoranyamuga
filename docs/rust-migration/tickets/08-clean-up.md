---
type: Ticket
title: "08 — Remove the old stack"
description: Remove Next.js, PostgreSQL, Drizzle, WorkOS and Docker after seven quiet days, and update the documents.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["07"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T09:51:11+09:00" }
---

# 08 — Remove the old stack

Part of [the map](../map.md).

## Scope

- Remove the Next.js app, Drizzle, WorkOS, Docker and Compose files, and the settings that belong to them.
- Rewrite README, RUNBOOK, HANDOFF, PLANNING and TASKS for the new system.
- The owner stops the Dokploy service and takes a last database backup.

## Done when

- [ ] No file names WorkOS, Drizzle or Dokploy, except as history
- [ ] A new contributor can run the project with the README only
