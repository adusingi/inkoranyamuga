---
type: Map
title: "Map: Inkoranyamuga to Rust on Cloudflare Workers"
description: Why and how the dictionary moves from Next.js and PostgreSQL to Rust on Cloudflare Workers, with decisions, ticket order, cutover and rules.
tags: [rust, cloudflare-workers, d1, mcp, migration]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T23:09:51+09:00" }
---

# Map: Inkoranyamuga to Rust on Cloudflare Workers

## Goal

One Cloudflare Worker in Rust serves the website, the REST API and an agent surface (MCP, UTCP, A2A card, `llms.txt`) for the terms of the dictionary (1,356 at the start, 1,624 since ticket 18). Tracking issue: [#1](https://github.com/adusingi/inkoranyamuga/issues/1). The old site stays live until the new one passes a comparison.

## Decisions of the owner

- **D1 Pages.** Server-rendered HTML in Rust (askama) with a small script.
- **D2 Data.** Cloudflare D1. Trigram search in Rust over all terms in memory. No PostgreSQL.
- **D3 Term data.** The data that RCHA published, committed as `data/dictionary.json`.
- **D4 Shared code first.** Sign-in, email, API tokens, rate limit and the agent surface come from [mobayilo-backend-kit](https://github.com/adusingi/mobayilo-backend-kit) by git tag. What the kit lacks is built there, not here.
- **D5 Sign-in.** Magic link with a 6-digit code. No Google sign-in now. No WorkOS.
- **D6 Access.** Anonymous: 30 requests per minute for one client, at most 20 results. With a free key: 120 per minute, at most 100 results.
- **D7 Tools.** `search_terms`, `get_term`, `list_domains`, `translate_term`.
- **D8 Legacy routes.** `/api/terms*` and `/api/domains` keep their behaviour and their 30 requests per minute.

## Decisions taken for the owner, accepted on 2026-12-22

- **N1 Counters.** Cloudflare's rate-limit binding keeps the counters. Reason: no database write for each request. Effect: the count is approximate and separate for each Cloudflare location. The email limits of sign-in stay exact, in D1.
- **N2 Site limit.** The pages have their own limit of 300 per minute for one client. Reason: search while typing, or one classroom behind one address, passes 30 per minute.
- **N3 Number errors.** `limit=abc` gives the default. Today it gives error 500.
- **N4 New keys** are shown once on the page and not sent by email. A new key replaces the active key of the account.
- **N5 Accounts** are email addresses, trimmed and in lowercase, so the imported keys belong to the person who signs in with the same address.
- **N6 Sender** is `noreply@mobayilo.com`.
- **N7 Cutover by Worker route,** not by DNS. Reason: the way back is to delete the route.
- **N8 Old key hashes stay.** Each old key has 192 random bits (`src/lib/api-keys.ts`), so a plain SHA-256 is safe.

## Order of work

```
kit v0.2.0 (agent-surface, api-tokens, rate-limit, mail gaps, review) ──┐
01 ink-core ── 02 worker-data ──┬── 03 agent-surface ◄──────────────────┘
                                └── 04 pages ──┐
                         03 ───────────────────┴── 05 accounts ── 06 preview ── 07 cutover ── 08 clean-up
```

Ticket 09 (a cheaper first request) follows ticket 02 and must be ready before ticket 06.

## Ways of working

- The CTO session plans, writes tickets, reviews each diff, runs each check again and merges. Workers write the code, one ticket each, on a feature branch from `development`.
- The CTO session may merge a reviewed ticket branch into local `development` and delete it (owner, 2026-12-22). A push, a tag, a change on `main` and a deploy need the yes of the owner each time.
- New sign-in and token logic gets a review by an agent that did not write it. The fixes get a review too.
- This repository is public: no personal information, no local paths, no secrets.

## Notes

- This bundle follows OKF v0.3. The map is `type: Map`. Tickets are `type: Ticket` with `x-wayfinder-type`, `x-wayfinder-status` and `x-wayfinder-blocked-by` in the frontmatter.
