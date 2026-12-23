---
type: Plan
title: PLANNING — Inkoranyamuga Online Dictionary
description: Architecture, stack and the main decisions of Inkoranyamuga on the Rust Worker.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T23:09:51+09:00" }
---

# PLANNING — Inkoranyamuga Online Dictionary

## Project

Inkoranyamuga is a searchable web edition, a REST API and a set of agent
tools for *Inkoranyamuga y'ikoranabuhanga* (2026), the Kinyarwanda IT
terminology dictionary that the Rwanda Cultural Heritage Academy (RCHA)
published as a PDF. It is an independent project, not affiliated with,
or endorsed by, RCHA.

- **Data:** 1,624 entries parsed from the PDF (`data/dictionary.json`;
  ticket 18 added the entries that the first parser lost). The one entry
  without a Kinyarwanda term is in `pipeline/short_list.json`.
- **Built by:** Mobayilo Academy (credited in the footer and on the about page).

## Architecture

```
Browser, API client or agent
   ↓ HTTPS, inkoranyamuga.mobayilo.com (proxied DNS record)
Cloudflare: Worker route inkoranyamuga.mobayilo.com/*
   ├── Static assets (public/: CSS, scripts, fonts), served before the Worker
   └── Worker "inkoranyamuga" (Rust, Wasm)
         ├── Pages (askama)        /, /results, /entry/{id}, /about, /api-docs, /contact, /get-api-key
         ├── Agent surface         /api/v1/…, /mcp, /a2a, /utcp, /.well-known/agent-card.json, /llms.txt
         ├── Older API routes      /api/terms, /api/terms/{id}, /api/domains (key needed)
         ├── Accounts              sign-in by email, API keys, contact form
         ├── Rate-limit bindings   seven counters (per minute, per location)
         └── Cron 17 3 * * *       deletes old sign-in and contact rows
   ↓
D1 "inkoranyamuga": domains, entries, the stored index in pieces,
api_tokens, the sign-in tables, contact_sends
   ↓ (mail only)
ZeptoMail HTTP API
```

The first request of an isolate reads the stored index from D1 in one
statement and keeps it in memory. Search runs in Rust over all terms in
memory.

## Stack

| Layer | Choice |
| --- | --- |
| Language | Rust (edition 2024), compiled to Wasm with `worker-build` |
| Runtime | Cloudflare Workers (Free plan), `wrangler` for local runs and deploys |
| Data | Cloudflare D1 |
| Pages | askama templates, plain CSS, a small script; no framework |
| Search | `crates/ink-core`: trigrams as `pg_trgm`, the same results as the old PostgreSQL search |
| Agent tools | `crates/ink-tools` on the kit crate `agent-surface` |
| Sign-in, keys, mail, limits | The kit crates `passwordless-auth`, `passwordless-email`, `api-tokens`, `mail-delivery`, `rate-limit` |
| Email | ZeptoMail HTTP API, sender `noreply@mobayilo.com`; Mailpit for local runs |
| CI | GitHub Actions: fmt, clippy (native and wasm32), tests, audit, deny, ESLint, dry-run deploys, Wasm size, end-to-end and browser tests |

## Decisions

The decisions of the move to Rust are in
[the map](rust-migration/map.md) (D1 to D8, N1 to N8). The ones that
shape the daily work:

- **Shared code first.** Sign-in, email, keys, rate limits and the agent
  surface come from `mobayilo-backend-kit` by git tag. A gap is fixed in
  the kit, not here.
- **Sign-in by email** with a 6-digit code or a link. No password and no
  third-party sign-in.
- **Access.** Without a key: 30 requests a minute and at most 20 results.
  With a free key: 120 and 100. The pages: 300 a minute for one client.
  The counters are approximate and per Cloudflare location; the daily
  mail limits are exact, in D1.
- **One definition of the tools.** REST, OpenAPI, MCP, A2A, UTCP, the
  agent card and `llms.txt` come from one registry.
- **The older API routes keep their answers** for existing clients.
- **A new key replaces the active key** of the account, and it is shown
  once, never emailed.

## Roadmap

| Phase | Scope | State |
| --- | --- | --- |
| V1 | Search, entry pages, REST API, contact form, about page | Done |
| V1.5 | Rust Worker on Cloudflare, agent surface, sign-in by email | Done (2026-12-23) |
| V2 | Community submission queue, review, editor accounts | Future |

## Code and data

The code is public under Apache-2.0. The dictionary entries come from the
PDF that RCHA published at [rwandaheritage.gov.rw](https://www.rwandaheritage.gov.rw/).
The repository holds the parsed entries as `data/dictionary.json`, not
the PDF. The Apache License does not cover the dictionary content.
`pipeline/` builds `data/dictionary.json` again from the PDF.
