---
okf_version: "0.3"
title: Rust migration
description: Map, tickets and log for the move of Inkoranyamuga to Rust on Cloudflare Workers.
---

# Rust migration

* [Map: Inkoranyamuga to Rust on Cloudflare Workers](map.md) - Why and how the dictionary moves from Next.js and PostgreSQL to Rust on Cloudflare Workers, with decisions, ticket order, cutover and rules.

## Tickets

* [01 — ink-core: dictionary types and search](tickets/01-ink-core.md) - Cargo workspace, the committed dictionary data, and trigram search that gives the same results as PostgreSQL pg_trgm.
* [02 — Worker, D1 schema and seed](tickets/02-worker-data.md) - The Worker loads the dictionary from D1 and answers the internal routes and the bodies of the legacy routes.
* [03 — Key check, REST /api/v1 and the agent surface](tickets/03-agent-surface.md) - The four tools in one registry, served as REST, OpenAPI, MCP, UTCP, A2A card and llms.txt, with limits per caller.
* [04 — Web pages in Rust](tickets/04-pages.md) - Server-rendered pages with the same look, nine themes and a small script.
* [05 — Accounts, API keys and contact form](tickets/05-accounts.md) - Sign-in with the kit, self-service API keys, import of the old keys with their owners, and the contact form.
* [06 — CI, preview and comparison with production](tickets/06-preview.md) - Continuous integration, a workers.dev preview, measurements on a deployed Worker, a real email test and a comparison with production.
* [07 — Cutover with a way back](tickets/07-cutover.md) - Move the domain to the Worker with a route, and keep the old site ready for seven days.
* [08 — Remove the old stack](tickets/08-clean-up.md) - Remove Next.js, PostgreSQL, Drizzle, WorkOS and Docker after seven quiet days, and update the documents.
* [09 — A cheaper first request](tickets/09-first-load.md) - Read the stored dictionary in place, so that the first request of a new isolate stays well below the 10 ms CPU limit of the free plan.
