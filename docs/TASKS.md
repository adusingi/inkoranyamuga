---
type: TaskList
title: TASKS — Inkoranyamuga Online Dictionary
description: Delivery slices, done work and open follow-ups for Inkoranyamuga.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-21T14:53:08+09:00" }
---

# TASKS.md — Inkoranyamuga Online Dictionary
*Last updated: 2026-06-06*
*Status: Production deployed and working — follow-up hardening remains*

---

## ✅ Slice 1 — Project scaffold + design system
**Branch:** `feat/scaffold` → merged `development`

- [x] Next.js 15 + TypeScript + Tailwind + shadcn/ui
- [x] Docker Compose: `app` (Next.js 3100) + `db` (PostgreSQL 16, port 5436)
- [x] `.env.example` with `DATABASE_URL`
- [x] `pnpm dev` starts Next.js; `docker compose up` starts PostgreSQL

---

## ✅ Slice 2 — Database schema, domain normalization, seed
**Branch:** `feat/db-seed` → merged `development`

- [x] Drizzle schema: `domains` + `entries` tables with `english_text` / `french_text` stored columns
- [x] `pg_trgm` extension + GIN indexes on `headword_kin`, `english_text`, `french_text`
- [x] 40 raw domain names → 19 canonical names (normalizeQuotes + DOMAIN_MAP)
- [x] Seed script: reads `data/dictionary.json`, inserts 1,356 entries idempotently
- [x] `pnpm db:seed` command wired in `package.json`

---

## ✅ Slice 3 — Search API + homepage UI
**Branch:** `feat/search` → merged `development`

- [x] `src/lib/search.ts`: composite pg_trgm similarity (headword ×2, English ×1, French ×1)
- [x] `GET /api/terms?q=&letter=&domain=&page=&limit=` — fuzzy search + letter filter
- [x] `GET /api/terms?letter=A` — ILIKE 'A%' alphabetical browsing (added post-build)
- [x] Homepage: search box + alphabet pills (A–Z) + paginated results

---

## ✅ Slice 4 — Entry detail API + page
**Branch:** `feat/entry-detail` → merged `development`

- [x] `GET /api/terms/[id]` — returns single entry or 404
- [x] `/entry/[id]` SSR page: Kinyarwanda-first layout with source PDF link
- [x] Shareable URLs: `/entry/rcha-it-000001`

---

## ✅ Slice 5 — Domain filter API + UI
**Branch:** `feat/domain-filter` → merged `development`

- [x] `GET /api/domains` — normalized domain list
- [x] Domain select dropdown in search UI

---

## ✅ Slice 6 — About page + footer attribution
**Branch:** `feat/about` → merged `development`

- [x] `/about` page: data source, PDF link (Apr 22 2026), RCHA credit, REST API reference
- [x] Footer: always-visible "Data published by RCHA (2026). Built by Mobayilo Academy."
- [x] Footer: About · Contact · RCHA · Mobayilo Academy nav links + ThemeSwitcher

---

## ✅ Slice 7 — Contact form
**Branch:** `feat/contact-form` → merged `development`
**Note:** Contact handling is server-side via ZeptoMail.

- [x] `/contact` page with native form UI
- [x] `POST /api/contact` forwards submissions via ZeptoMail to `CONTACT_EMAIL`

---

## ✅ Slice 8 — Production deployment config
**Branch:** `feat/deployment` → merged `development`

- [x] Multi-stage Dockerfile (Node 22 Alpine, non-root `nextjs` user, standalone output)
- [x] `docker-compose.prod.yml`: health checks, production env wiring, startup against PostgreSQL
- [x] `.env.production.example`: `DOMAIN`, `POSTGRES_PASSWORD`
- [x] `.dockerignore`: excludes `data/dictionary.json`, `.env*`, `node_modules`

## ✅ Post-deploy — Production Docker fixes
**Branches:** `main`, `development`

- [x] Runtime image now includes `curl` for container health checks
- [x] Runtime image now includes production dependencies required by seed/startup scripts
- [x] `check-and-seed.ts` no longer fails on top-level `await`
- [x] Production startup now builds `DATABASE_URL` from `POSTGRES_*` parts so reserved characters in passwords are encoded safely
- [x] Production app confirmed working after deploy

---

## ✅ Post-build — Theme system + design refresh
**Branches:** `feat/proto-alpha-bar`, `feat/theme-system`, `fix/*` → all merged `development`

- [x] 9-theme system (vesper, catppuccin, tokyo-night, gruvbox, nord, osaka-jade + 3 light)
- [x] ThemeSwitcher in footer (localStorage-persisted, keyboard navigable)
- [x] Fonts: Cormorant Garamond (display) + IBM Plex Mono (mono) via `next/font`
- [x] Alphabet pills bar (A–Z) integrated into search
- [x] Entry headwords: 18px Cormorant Garamond; translations: 15px

## ✅ Post-deploy — API key registration gate
**Branch:** `codex/workos-api-key-gate`

- [x] `/get-api-key` now requires WorkOS registration/sign-in before issuance
- [x] API key request endpoint now trusts the signed-in WorkOS session email instead of free-form email input
- [x] WorkOS AuthKit callback and required environment wiring added

---

## 🚀 Next — Post-deploy follow-up
See [HANDOFF.md](HANDOFF.md).

- [ ] Smoke-test the production user flows end to end: search, entry detail, API key request, contact form
- [ ] Verify ZeptoMail delivery for both `/get-api-key` and `/contact`
- [ ] Capture final Dokploy environment and deployment notes in docs if anything differs from the current runbook
- [ ] Decide whether to add a production smoke test or health endpoint that covers DB connectivity more directly
- [x] Publish the code as a new public repo (Apache-2.0) with a fresh history; old private repo kept as `inkoranyamuga-archive`
- [x] Remove RCHA PDF and extracted data from git; `pipeline/` rebuilds `data/dictionary.json` from the PDF
- [x] Correct RCHA name (Rwanda Cultural Heritage Academy) and state that the project is not affiliated with RCHA

## 🔜 Next — Cloudflare move (decided 2026-12-21, not started)
- [ ] Add a clean MCP + REST API, modelled on the `world-time` project
- [ ] Replace WorkOS with Better Auth (magic link via ZeptoMail HTTP API; Google OAuth env-gated). This also removes `src/proxy.ts`, which OpenNext on Cloudflare cannot run (Node.js middleware)
- [ ] Move hosting from Dokploy (DigitalOcean droplet) to Cloudflare Workers; choose the database (D1 vs Postgres + Hyperdrive)
- [ ] Deploy to a workers.dev URL first; switch `inkoranyamuga.mobayilo.com` only after the owner checks it
