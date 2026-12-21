---
type: Plan
title: PLANNING — Inkoranyamuga Online Dictionary
description: Architecture, stack and strategic decisions for Inkoranyamuga.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-21T14:53:16+09:00" }
---

# PLANNING.md — Inkoranyamuga Online Dictionary
*Architecture, Stack, and Strategic Decisions*
*Last updated: 2026-06-05*

---

## Project Overview

**Inkoranyamuga** is an online, searchable version of the Rwanda Cultural Heritage Academy's *Inkoranyamuga y'ikoranabuhanga* (2026) — the official Kinyarwanda IT terminology dictionary. It provides a public search interface and a REST API so developers can look up canonical Kinyarwanda terms programmatically.

**Data source:** 1,356 entries parsed from the RCHA-published PDF  
**Built by:** Mobayilo AI Coding Academy (credited in footer only — no branding on the site)  
**Affiliation:** Independent project — not affiliated with, or endorsed by, RCHA  
**Design language:** Notion.so / Tally.so — white, typographic, minimal, zero logos

---

## Architecture Overview

```
Browser
   ↓ HTTPS
Next.js 15 App (App Router)
   ├── Route Handlers  →  /api/terms, /api/terms/[id], /api/domains
   ├── Pages           →  /, /entry/[id], /about, /contact
   └── Server Actions  →  contact form email submission
        ↓
     Drizzle ORM
        ↓
  PostgreSQL 16 + pg_trgm
  (entries + domains tables)
```

Single-service deployment — one Next.js container, one PostgreSQL container.

---

## Technology Stack

| Layer | Choice | Reason |
|---|---|---|
| Framework | Next.js 15 (App Router) | API routes + SSR in one process |
| Language | TypeScript (strict) | Type safety across data layer and UI |
| Styling | Tailwind CSS + shadcn/ui | Utility-first, consistent with Notion aesthetic |
| ORM | Drizzle | SQL-like queries, lightweight, natural fit for `pg_trgm` |
| Database | PostgreSQL 16 + `pg_trgm` | Fuzzy trilingual search across diacritics |
| Email | ZeptoMail HTTP API | Contact form submission → maintainers' inbox (`CONTACT_EMAIL`) |
| Deployment | Docker Compose + Dokploy | VPS-native, container portability |
| Hosting | DigitalOcean droplet running Dokploy, behind the Cloudflare proxy | The first plan was a Hetzner Johannesburg VPS; production runs on DigitalOcean |

---

## Project Structure

```
inkoranyamuga/
├── src/
│   ├── app/
│   │   ├── (site)/
│   │   │   ├── page.tsx              # Search homepage
│   │   │   ├── entry/[id]/page.tsx   # Entry detail
│   │   │   ├── about/page.tsx        # Attribution
│   │   │   └── contact/page.tsx      # Submission form
│   │   └── api/
│   │       ├── terms/route.ts        # GET /api/terms?q=&domain=&page=&limit=
│   │       ├── terms/[id]/route.ts   # GET /api/terms/[id]
│   │       └── domains/route.ts      # GET /api/domains
│   ├── components/
│   │   ├── search-box.tsx
│   │   ├── entry-card.tsx
│   │   ├── entry-detail.tsx
│   │   └── domain-filter.tsx
│   ├── lib/
│   │   ├── db/
│   │   │   ├── schema.ts             # Drizzle schema
│   │   │   └── index.ts              # DB client
│   │   └── search.ts                 # Search module (pg_trgm query logic)
│   └── actions/
│       └── contact.ts                # Server Action: send email
├── scripts/
│   └── seed.ts                       # One-time seed from dictionary.json
├── data/
│   └── dictionary.json               # Built locally by pipeline/run.sh — not in git (RCHA content)
├── infra/
│   ├── docker-compose.yml            # Dev
│   └── docker-compose.prod.yml       # Production
└── docs/
```

---

## Key Architectural Decisions

### Why Drizzle over Prisma?
The dictionary is primarily read-only after seeding. `pg_trgm` similarity queries require near-raw SQL — Drizzle's SQL-like query builder makes these natural. Prisma's abstraction layer creates friction for custom similarity expressions.

### Why PostgreSQL + `pg_trgm` over SQLite?
Future versions will allow community submissions, requiring writes. `pg_trgm` provides trigram-based fuzzy search across Kinyarwanda diacritics (â, î, û, ê) that SQLite FTS5 cannot match without custom extensions.

### Why a single Next.js container?
The app is simple enough that separating frontend from API adds operational complexity for no benefit. Next.js Route Handlers serve the REST API; Server Actions handle the contact form. One container = one deployment unit.

### Hosting
Production runs as a Dokploy app on a DigitalOcean droplet. Cloudflare proxies `inkoranyamuga.mobayilo.com` (DNS record proxied, origin on the droplet). The first plan was a Hetzner Johannesburg VPS, for the lowest latency to Kigali; it was not used. A move to Cloudflare Workers is planned (see TASKS.md).

### Search module boundary
All `pg_trgm` query logic lives in `lib/search.ts` behind a single interface:
```ts
search(query: string, options?: SearchOptions): Promise<SearchResult>
```
No component or route handler constructs SQL directly — only the search module does.

---

## Database Schema

```sql
-- Normalized domain labels (cleaned from raw 40-variant strings in source data)
CREATE TABLE domains (
  id   serial PRIMARY KEY,
  name text UNIQUE NOT NULL
);

-- Dictionary entries
CREATE TABLE entries (
  id             serial PRIMARY KEY,
  entry_id       text UNIQUE NOT NULL,   -- "rcha-it-000001"
  headword_kin   text NOT NULL,
  pronunciation  text,
  synonym_kin    text,
  english_terms  text[] NOT NULL,
  french_terms   text[] NOT NULL,
  domain_id      integer REFERENCES domains(id),
  definition_kin text NOT NULL,
  source_page    integer,
  source_year    integer
);

-- pg_trgm GIN indexes for fuzzy search
CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE INDEX idx_entries_headword_trgm   ON entries USING GIN (headword_kin gin_trgm_ops);
CREATE INDEX idx_entries_english_trgm    ON entries USING GIN (array_to_string(english_terms, ' ') gin_trgm_ops);
CREATE INDEX idx_entries_french_trgm     ON entries USING GIN (array_to_string(french_terms, ' ') gin_trgm_ops);
```

---

## REST API Contract

All responses: `Content-Type: application/json`

### `GET /api/terms`
Query params: `q` (string), `domain` (string), `page` (int, default 1), `limit` (int, default 20, max 100)
```json
{
  "data": [{ "entry_id": "rcha-it-000001", "headword_kin": "...", ... }],
  "total": 42,
  "page": 1,
  "limit": 20
}
```

### `GET /api/terms/[id]`
Path param: `entry_id` string (e.g. `rcha-it-000001`)
Returns single entry object or `404`.

### `GET /api/domains`
```json
{ "data": [{ "id": 1, "name": "Computer Science" }] }
```

---

## Entry Page Layout (Kinyarwanda-first)

```
Ububiko bw'amakuru
u·bu·bi·ko bw'a·ma·ku·ru
──────────────────────────────────────────
Ububiko bw'amakuru ni... [Kinyarwanda definition]

English   Database · Data store
French    Base de données · Entrepôt de données
Domain    Computer Science
Source    Inkoranyamuga y'ikoranabuhanga, p.12 (2026)
```

---

## Phase Roadmap

| Phase | Scope | Status |
|---|---|---|
| **V1** | Search, entry pages, REST API, contact form, about page | Current |
| **V2** | Community submission queue, admin review, RCHA-authenticated editors | Future |
| **V3** | Enriched API (webhooks, versioning), mobile app | Future |

---

## Code and Data

The code is public under Apache-2.0. The dictionary content belongs to Rwanda Cultural Heritage Academy (RCHA): the publication states that all rights are reserved. So the repository contains no extracted entries and no copy of the PDF. `pipeline/` rebuilds `data/dictionary.json` from a copy of the PDF that each person downloads from [rwandaheritage.gov.rw](https://www.rwandaheritage.gov.rw/).

This project is independent. It is not affiliated with, or endorsed by, RCHA.
