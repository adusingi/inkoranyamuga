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
* [04 — Web pages in Rust](tickets/04-pages.md) - Server-rendered pages with the same look, ten themes and a small script.
* [05 — Accounts, API keys and contact form](tickets/05-accounts.md) - Sign-in with the kit, self-service API keys, import of the old keys with their owners, and the contact form.
* [06 — CI, preview and comparison with production](tickets/06-preview.md) - Continuous integration, a workers.dev preview, measurements on a deployed Worker, a real email test and a comparison with production.
* [07 — Cutover](tickets/07-cutover.md) - Make the production Worker, move the domain to it with a route, check it, and monitor the CPU time for seven days.
* [08 — Remove the old stack](tickets/08-clean-up.md) - Remove Next.js, PostgreSQL, Drizzle, WorkOS and Docker after the old site is gone, and update the documents.
* [09 — A cheaper first request](tickets/09-first-load.md) - Read the stored dictionary in place, so that the first request of a new isolate stays well below the 10 ms CPU limit of the free plan.
* [10 — A correction in a few seconds](tickets/10-easy-suggestion.md) - A visitor suggests a correction from the page of an entry with one text field, and the contact form asks only for what is necessary.
* [11 — The exact term comes first](tickets/11-exact-first.md) - A search puts the entries that have exactly the typed term before all similar entries; the legacy routes keep their order.
* [12 — A new look: green and white, with the entry on the right](tickets/12-new-look.md) - One look in green and white, a larger text font, a large search bar, and the entry next to the results on a wide screen.
* [13 — The page is centred on a big screen](tickets/13-wide-screen.md) - On a screen wider than 1440 px, the header and the columns stay together in the middle, at most 1440 px wide.
* [14 — Tools for agents that translate, teach and write](tickets/14-agent-tools.md) - Find the official terms in a text, check a translation, and suggest terms while a person types, on every agent interface.
* [15 — A clear guide](tickets/15-guide.md) - Seven numbered pages, from the first search to an agent that translates, teaches or suggests terms.
* [16 — Other agents call the dictionary with A2A](tickets/16-a2a.md) - The kit goes to v0.6.0, and the seven tools answer A2A messages at /a2a.
* [17 — Complete definitions](tickets/17-cut-definitions.md) - About 80 definitions that stop at a page end, or run into the next entry, become the full text of the book.
* [18 — Every entry of the book, with its main term](tickets/18-complete-dictionary.md) - The entries that the old parser lost, and the main term of the book as the headword.
* [19 — The guide lets the agent do the work](tickets/19-agent-does-it.md) - A prototype: one line to paste, the agent connects the dictionary, and example use cases.
* [20 — The guide starts from the job, for people who localise software](tickets/20-guide-for-localisation.md) - Version B of the prototype, `setup.md` for the agent, and an address for each job.
* [21 — Main terms without the fill dashes of the book](tickets/21-fill-dashes.md) - Five main terms have the fill dashes of the book; the dictionary shows the term without them, as the pronunciation of the book does.
* [22 — A faster first search](tickets/22-first-search.md) - Where the CPU time of a first search goes, and less of it.

## Reviews

* [Security review of ticket 05 — accounts, API keys, key import, contact form](reviews/05-accounts.md) - Adversarial review of the branch feat/accounts of ink-worker (sign-in by code and link, sessions, self-service API keys, the import of old keys, the contact form), with probes run against a local Worker, Mailpit and real SQLite, the host duties of the kit v0.2.0 checked one by one, and a verdict.
* [Second security review of ticket 05 — the fixes of M1 and L1 to L4](reviews/05-accounts-fixes.md) - Adversarial re-check of the review fixes on feat/accounts of ink-worker (the IPv6 /48 mail limit, the answer rules of the account paths, "used" after 2xx, sign out everywhere, the import count check, the copy button, GET /contact in the account handler), with probes against a local Worker, Mailpit and local D1, and a verdict.
* [Comparison of the legacy routes](reviews/06-comparison.md) - Every legacy route of the live site and the preview: status, content type and body of 459 requests; 0 real differences.
