---
type: Handoff
title: HANDOFF — Inkoranyamuga
description: The state of the site on the Rust Worker, where each part is, what is open, and what a new maintainer must know first.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T19:42:09+09:00" }
---

# HANDOFF — Inkoranyamuga

## State

Since 2026-12-23, `inkoranyamuga.mobayilo.com` is one Cloudflare Worker in
Rust with one D1 database. The old site and its database are
gone; its last code is in git under the tag `nextjs-final`. There is no
way back to it.

| Part | Where |
| --- | --- |
| Search, entry pages, about, API pages | `crates/ink-worker/src/pages`, `templates/`, `public/` |
| REST API, MCP, A2A, UTCP, the agent card, `llms.txt` | `crates/ink-tools` (the seven tools; the search of `find_terms`, `check_translation` and `suggest_terms` is in `crates/ink-core`), served by `crates/ink-worker` |
| Older API routes (`/api/terms`, `/api/domains`) | `crates/ink-worker/src/routes.rs`, `src/auth.rs` |
| Sign-in by email, API keys, contact form | `crates/ink-worker/src/account*` ([ACCOUNTS.md](../crates/ink-worker/ACCOUNTS.md)) |
| Search and the stored index | `crates/ink-core` |
| Tables | `crates/ink-worker/migrations/` |
| Environments, bindings, route | `crates/ink-worker/wrangler.jsonc` |
| Sign-in, email, keys, rate limits, agent surface | The shared crates of `mobayilo-backend-kit`, by git tag (root `Cargo.toml`) |

## What to know first

- **Production has no backup.** The keys and the sign-in data are only in
  the production D1. Never delete it or the production Worker.
- **CI does not deploy.** A person deploys with Wrangler
  ([RUNBOOK.md](RUNBOOK.md), "Deploy to production"). Migrate first, then
  deploy.
- **The DNS record of the name must stay proxied**, or the route stops
  ([RUNBOOK.md](RUNBOOK.md)).
- **Workers Free plan.** The first request of a new isolate takes more
  than 10 ms of CPU time; Cloudflare has stopped none so far. Watch the
  CPU time after each release.
- **Secrets** are Worker secrets: `AUTH_MASTER_KEY`,
  `ZEPTOMAIL_SEND_MAIL_TOKEN`, `CONTACT_EMAIL`
  ([RUNBOOK-ACCOUNTS.md](RUNBOOK-ACCOUNTS.md)). None is in the
  repository.
- **Logs stay off**, because the sign-in link has a token in its URL.

## Open

See [TASKS.md](TASKS.md).

## Contacts

| Role | Contact |
| --- | --- |
| Publisher of the dictionary | Rwanda Cultural Heritage Academy (RCHA), rwandaheritage.gov.rw. The project is independent and not affiliated with RCHA. |
| Builder | Mobayilo Academy, academy.mobayilo.com |
| Repository | github.com/adusingi/inkoranyamuga (public, Apache-2.0 for the code) |
