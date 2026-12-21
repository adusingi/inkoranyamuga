---
type: Handoff
title: HANDOFF — Production Deployment on Dokploy
description: Step-by-step deployment of Inkoranyamuga on Dokploy, with environment variables, webhook and checks.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-21T14:53:08+09:00" }
---

# HANDOFF — Production Deployment on Dokploy
*Updated: 2026-06-06 · Target: inkoranyamuga.mobayilo.com*

---

## Current state

Production is deployed and working. The main deployment blocker today was the production Docker startup path, which is now fixed on both `main` and `development`.

| Area | Status |
|---|---|
| Next.js app — search, entry detail, about, contact | ✅ |
| PostgreSQL 16 + pg_trgm fuzzy search | ✅ |
| Redesigned homepage — 2-column sidebar layout | ✅ |
| Alphabet pills + domain filter in sidebar | ✅ |
| API key system (`/get-api-key`, `/api-docs`) | ✅ |
| Zeptomail — auto email API keys on request | ✅ |
| Native contact form → Zeptomail | ✅ |
| Multi-stage Dockerfile + `output: standalone` | ✅ |
| `docker-compose.prod.yml` with production env wiring | ✅ |
| Drizzle migration SQL ready | ✅ |
| GitHub Actions — CI on development, auto-deploy on main | ✅ |

Recent production fixes:
- runtime image now includes `curl` for health checks
- runtime image now includes production dependencies needed by startup scripts
- `check-and-seed.ts` no longer fails under `tsx`
- database passwords with reserved URL characters are now handled safely by building `DATABASE_URL` in `scripts/entrypoint.sh`

---

## If you continue deployment/stabilization work

You need:

1. **DigitalOcean droplet** with Dokploy installed and Traefik running with a `letsencrypt` cert resolver
2. **DNS** — `inkoranyamuga.mobayilo.com` A record pointing at the server IP
3. **All env var values** ready (listed in step 3 below)
4. A regenerated **Zeptomail token** — the one used in dev should be rotated before production

---

## Step-by-step

### 1 — Create the Dokploy application

In the Dokploy dashboard:

1. **New Service → Application → Docker Compose**
2. Source: **GitHub** → repo `adusingi/inkoranyamuga`, branch `main`
3. Compose file path: `docker-compose.prod.yml`
4. Save — do **not** deploy yet

---

### 2 — Set environment variables

In Dokploy → your app → **Environment** tab, add all of these:

```env
NEXT_PUBLIC_SITE_URL=https://inkoranyamuga.mobayilo.com

# Database — Dokploy generates the volume; pick a strong password
POSTGRES_PASSWORD=<strong-random-password>

# Zeptomail — full token value including the "Zoho-enczapikey " prefix
ZEPTOMAIL_TOKEN=Zoho-enczapikey <your-token>
ZEPTOMAIL_FROM=agent@mobayilo.com

# Contact form — where submissions are forwarded
CONTACT_EMAIL=<inbox-that-receives-contact-form-mail>

# Admin — protects /api/admin/* key-management endpoints
ADMIN_SECRET=<strong-random-string>
```

---

### 3 — Wire up the GitHub Actions deploy webhook

This lets every push to `main` auto-deploy.

1. In Dokploy → your app → **Deploy** tab → copy the **Webhook URL**
2. In GitHub → repo `adusingi/inkoranyamuga` → **Settings → Secrets → Actions → New secret**
   - Name: `DOKPLOY_WEBHOOK_URL`
   - Value: the URL you just copied
3. Done — the `deploy.yml` action calls this on every push to `main`

---

### 4 — First deploy

This has now been done successfully. Use this section as reference for rebuilds or new environments.

Watch the logs — the app is ready when you see:
```
▲ Next.js ready on http://0.0.0.0:3000
```

**Everything is automatic on first boot:**
- PostgreSQL runs `scripts/db-init.sql` → creates all tables + `pg_trgm` extension
- The app's `entrypoint.sh` checks if `entries` is empty → seeds 1,356 terms if so
- On every subsequent restart both steps are skipped (data already there)

---

### 5 — Verify

```bash
# Health — internal no-auth endpoint
curl https://inkoranyamuga.mobayilo.com/api/internal/domains
# Expected: JSON array of 19 domains

# Entry count
curl https://inkoranyamuga.mobayilo.com/api/internal/terms?limit=1 | jq '.total'
# Expected: 1356

# Protected API endpoint (replace with a real key from /get-api-key)
curl https://inkoranyamuga.mobayilo.com/api/terms/rcha-it-000001 \
  -H "Authorization: Bearer ink_live_<your-key>"
# Expected: JSON entry for the first term
```

---

## Post-deploy checklist

- [ ] Homepage loads, search returns results
- [ ] Alphabet pills (A–Z) filter correctly
- [ ] Domain dropdown filters results
- [ ] Entry detail page renders (`/entry/rcha-it-000001`)
- [ ] `/api-docs` renders with sidebar and code tabs
- [ ] `/get-api-key` form submits — email arrives at applicant inbox
- [ ] `/contact` form submits — email arrives at `CONTACT_EMAIL`
- [ ] `/about` page renders
- [ ] HTTPS certificate valid (green padlock — issued by Traefik via Let's Encrypt)
- [ ] GitHub Actions: push to `development` triggers CI; push to `main` triggers deploy

---

## Auto-deploy going forward

Once the webhook secret is set:

```
git push origin main
→ GitHub Actions deploy.yml fires
→ Dokploy webhook called
→ Dokploy rebuilds the Docker image and restarts the container
```

CI runs on `development` only (main is always a fast-forward — no duplicate runs).  
Path detection skips the build for docs-only commits.

---

## Rollback

In Dokploy dashboard: **Services → inkoranyamuga → Deployments → select previous → Redeploy**

Or on the server:
```bash
docker compose -f /path/to/docker-compose.prod.yml down
docker compose -f /path/to/docker-compose.prod.yml up -d
```

---

## Architecture

```
Browser
  └── Traefik (TLS, letsencrypt cert)
        └── inkoranyamuga-app  (Next.js, port 3100)
              ├── /                     → 2-column search UI
              ├── /entry/[id]           → SSR entry detail
              ├── /api-docs             → API reference docs
              ├── /get-api-key          → self-serve key signup
              ├── /contact              → native contact form
              ├── /api/internal/*       → no-auth routes for browser UI
              ├── /api/terms            → protected — list entries
              ├── /api/terms/[id]       → protected — single entry
              ├── /api/domains          → protected — domain list
              ├── /api/keys/request     → generate + email API key
              └── /api/contact          → forward contact form via Zeptomail
        └── inkoranyamuga-db (PostgreSQL 16, internal only)
              ├── entries      (1,356 rows)
              ├── domains      (19 rows)
              └── api_keys     (grows with signups)
```

---

## Key contacts

| Role | Contact |
|---|---|
| Data owner | Rwanda Cultural Heritage Academy — rwandaheritage.gov.rw |
| Builder | Mobayilo Academy — academy.mobayilo.com |
| Repo | github.com/adusingi/inkoranyamuga (public, Apache-2.0; dictionary data is not in the repo) |
