---
type: Runbook
title: RUNBOOK — Inkoranyamuga Online Dictionary
description: How to set up, run, seed, deploy and troubleshoot Inkoranyamuga.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T15:46:38+09:00" }
---

# RUNBOOK — Inkoranyamuga Online Dictionary

---

## Ports at a Glance

| Service | Port | URL |
|---|---|---|
| Next.js app | 3100 | http://localhost:3100 |
| PostgreSQL | 5436 | localhost:5436 |
| Rust Worker (`wrangler dev`, local) | 8791 | https://localhost:8791 (self-signed) |
| Mailpit (local mail, for the Worker) | 8025 (HTTP), 1025 (SMTP) | http://127.0.0.1:8025 |

---

## First-Time Setup

```bash
# 1. Clone the repo
git clone https://github.com/adusingi/inkoranyamuga
cd inkoranyamuga

# 2. Install dependencies
pnpm install

# 3. Copy environment file
cp .env.example .env.local
# Only required variable: DATABASE_URL (default works if using Docker Compose)

# 4. Build the dictionary data file (not committed to git — RCHA content)
#    Download the RCHA PDF first; see pipeline/README.md
PDF_PATH=/path/to/Inkoranyamuga_y_ikoranabuhanga.pdf ./pipeline/run.sh

# 5. Start PostgreSQL
docker compose up -d db

# 6. Run database migrations
pnpm db:migrate

# 7. Seed the database (one-time, idempotent)
pnpm db:seed

# 8. Start the dev server
pnpm dev
```

Visit http://localhost:3100

---

## Daily Development

```bash
# Start PostgreSQL (if not running)
docker compose up -d db

# Start Next.js dev server
pnpm dev
```

---

## Environment Variables

| Variable | Required | Description |
|---|---|---|
| `DATABASE_URL` | Yes | PostgreSQL connection string |
| `WORKOS_API_KEY` | API key signup | WorkOS server API key |
| `WORKOS_CLIENT_ID` | API key signup | WorkOS AuthKit client ID |
| `WORKOS_COOKIE_PASSWORD` | API key signup | Secret used to encrypt WorkOS session cookies |
| `WORKOS_REDIRECT_URI` | API key signup | Callback URL for WorkOS AuthKit |
| `NEXT_PUBLIC_WORKOS_REDIRECT_URI` | API key signup | Same callback URL exposed for the current AuthKit package version |
| `ZEPTOMAIL_TOKEN` | Production | ZeptoMail API token for API key and contact emails |
| `ZEPTOMAIL_FROM` | Production | Verified sender address for ZeptoMail |
| `CONTACT_EMAIL` | Production | Recipient for `/contact` submissions |
| `ADMIN_SECRET` | Production | Protects admin-only key-management operations |

The production app uses ZeptoMail for API key delivery and contact-form forwarding.
API keys are no longer issued from a free email form alone — users must sign in or register with WorkOS first.

---

## Database

### Run migrations
```bash
pnpm db:migrate
```

### Seed from dictionary.json (one-time, idempotent)
```bash
pnpm db:seed
```
> Requires `data/dictionary.json` (gitignored — build it with `pipeline/run.sh`), or set `DICTIONARY_PATH`.

### Open Drizzle Studio (local DB GUI)
```bash
pnpm db:studio
```

### Verify seed
```bash
docker exec -it inkoranyamuga-db-1 psql -U postgres -d inkoranyamuga \
  -c "SELECT count(*) FROM entries;"
# Expected: 1356
```

### Connect directly to PostgreSQL
```bash
docker exec -it inkoranyamuga-db-1 psql -U postgres -d inkoranyamuga
```

---

## API Smoke Tests

```bash
# Fuzzy search
curl "http://localhost:3100/api/terms?q=database"

# Alphabetical letter browse
curl "http://localhost:3100/api/terms?letter=A&limit=5"

# Single entry
curl "http://localhost:3100/api/terms/rcha-it-000001"

# All domains
curl "http://localhost:3100/api/domains"

# Filter by domain
curl "http://localhost:3100/api/terms?domain=Computer+Science&limit=5"
```

---

## Theme System

The site ships with 9 themes (default: **vesper**). Users switch via the footer ThemeSwitcher.
Theme preference is persisted to `localStorage` under the key `inkoranyamuga-theme`.

Available themes: vesper · catppuccin · tokyo-night · gruvbox · nord · osaka-jade ·
catppuccin-latte · solarized-light · rose-pine-dawn

---

## Docker Compose (local)

```bash
# Start all services
docker compose up -d

# Stop all services
docker compose down

# View logs
docker compose logs -f

# Reset database (destructive)
docker compose down -v
docker compose up -d db
pnpm db:migrate
pnpm db:seed
```

---

## Rust Worker (local mode)

The Rust port (`crates/ink-worker`, see `docs/rust-migration/map.md`) runs
under `wrangler dev` with a local D1. No Cloudflare account or login is
needed. You need the Rust toolchain of `rust-toolchain.toml`,
`cargo install worker-build@^0.9` and Node.js 22 or later.

```bash
cd crates/ink-worker
npm install                                            # wrangler, pinned in package.json
npx wrangler d1 migrations apply DB --local            # fresh local D1: dictionary, API keys, sign-in
(cd ../.. && cargo xtask seed)                         # writes target/seed/dictionary.sql
npx wrangler d1 execute DB --local --file ../../target/seed/dictionary.sql
npm run dev                                            # https on 8791 with PUBLIC_ORIGIN; builds with worker-build

curl -sk 'https://localhost:8791/api/internal/terms?q=computer'
curl -sk 'https://localhost:8791/api/internal/domains'
curl -sk -i 'https://localhost:8791/api/terms'         # 401: a key is needed (table api_tokens)
curl -sk 'https://localhost:8791/api/v1/translate?term=computer'   # agent surface, no key needed
curl -sk 'https://localhost:8791/llms.txt'
```

- The agent surface (`/api/v1/…`, `/mcp`, `/utcp`,
  `/.well-known/agent-card.json`, `/llms.txt`) needs the Worker variable
  `PUBLIC_ORIGIN` (the public origin of the site, for example
  `https://example.org`); the pages (canonical links, sitemap) and
  sign-in use it too. Without it, these paths answer 500 and the log
  says `PUBLIC_ORIGIN: Missing`. `npm run dev` passes
  `https://localhost:8791`. It is never taken from the `Host` header.
- Rate limits are the six `ratelimits` bindings of `wrangler.jsonc`
  (namespace ids 2031 to 2036); they work in local mode too.

- The seed is idempotent: run it again after a change of
  `data/dictionary.json`; an unchanged file changes no row.
- A running isolate keeps the dictionary that it loaded. After a new seed,
  restart `wrangler dev` (in production: deploy, which starts new isolates).
- `bash scripts/e2e.sh` (in `crates/ink-worker`) tests all of this on a
  fresh local D1 under `.wrangler/e2e`; `bash scripts/cpu.sh` then measures
  CPU time (see `crates/ink-worker/README.md`). After it,
  `bash scripts/e2e-agent.sh` tests the keys, the limits and the agent
  surface, and `bash scripts/conformance.sh` runs the official MCP client
  and python-utcp (needs `uv`). `bash scripts/e2e-accounts.sh` tests
  sign-in, keys, the import and contact with its own Mailpit (ports 8793
  and 18026).

### Accounts in the Worker (sign-in, keys, contact)

Behaviour: `crates/ink-worker/ACCOUNTS.md`. No real inbox or secret in the repository:

| Name | Kind | Value |
|---|---|---|
| `PUBLIC_ORIGIN` | variable | The public `https://` origin; sign-in refuses `http://`. |
| `AUTH_MASTER_KEY` | secret | 64 hexadecimal digits (`openssl rand -hex 32`); a new value ends every sign-in in progress. |
| `ZEPTOMAIL_SEND_MAIL_TOKEN` | secret | The ZeptoMail send token. Without a provider, sign-in and contact answer 503. |
| `CONTACT_EMAIL` | secret | The inbox of the contact form. |
| `EMAIL_FROM`, `EMAIL_FROM_NAME` | variable | In `wrangler.jsonc`: `noreply@mobayilo.com`, `Inkoranyamuga`. |
| `APP_DEPLOYMENT`, `MAILPIT_ENABLED`, `MAILPIT_URL` | variable | Local only: `development`, `true`, `http://127.0.0.1:8025`. Never in production: a missing `APP_DEPLOYMENT` is production, which refuses Mailpit. |

Set a secret with `npx wrangler secret put <NAME>`. Locally: the local
values, a new `AUTH_MASTER_KEY` and a test `CONTACT_EMAIL` go in
`crates/ink-worker/.dev.vars` (git-ignored); then `mailpit`, `npm run dev`.

**Import of the old keys** (once; stop key changes in the old app first;
`SHOW timezone;` in the old database must say `UTC`, as the old times
have no zone). Both files stay outside the repository; the SQL is a new
file (mode 0600), revoked keys are not imported, a second run changes
nothing, the report holds counts only. Delete both files after it:

```bash
docker exec -i -e PGOPTIONS='-c datestyle=ISO' <db-container> psql -U postgres -d inkoranyamuga \
  -c "\copy (SELECT key_hash, key_prefix, name, email, created_at, revoked_at FROM api_keys ORDER BY id) TO STDOUT WITH (FORMAT csv, HEADER true)" \
  > ~/import/api_keys.csv
cargo xtask import-keys ~/import/api_keys.csv ~/import/api_keys.sql
npx wrangler d1 execute DB --remote --file ~/import/api_keys.sql   # from crates/ink-worker
```

---

## Production (Dokploy on a DigitalOcean droplet, behind the Cloudflare proxy)

See `docs/HANDOFF.md` for the full deployment walkthrough.

### Deploy
Push `main` — Dokploy webhook triggers automatic rebuild and deploy.

Set production env vars before deploy. At minimum, `POSTGRES_PASSWORD` must be present or
`docker compose -f docker-compose.prod.yml` will fail fast instead of starting with a blank password.
The production entrypoint now builds `DATABASE_URL` from `POSTGRES_*` parts so special characters
in the password do not break Postgres URL parsing.
For WorkOS AuthKit, set both `WORKOS_REDIRECT_URI` and `NEXT_PUBLIC_WORKOS_REDIRECT_URI`.
The production Docker build also reads `NEXT_PUBLIC_WORKOS_REDIRECT_URI`, so changing that value
requires rebuilding the app image, not only restarting the container.

### Seed on first deploy
```bash
# The image does not contain the data. On an empty database the app logs
# "no dictionary file" and starts without entries. To seed:
# 1. Copy data/dictionary.json from the repository into the app container
docker cp data/dictionary.json <app-container>:/tmp/dictionary.json

# 2. Run the seed inside the container
docker exec -e DICTIONARY_PATH=/tmp/dictionary.json <app-container> tsx /app/scripts/seed.ts
```

### View production logs
Via Dokploy UI → Services → inkoranyamuga → Logs

---

## Common Issues

### `pg_trgm` extension missing
```
ERROR: function similarity(text, text) does not exist
```
Fix: re-run `pnpm db:migrate` — the seed script calls `CREATE EXTENSION IF NOT EXISTS pg_trgm`.

### Port 5436 already in use
Stop the conflicting process or change the host port in `docker-compose.yml`.

### Seed runs but 0 entries
Check that `data/dictionary.json` exists. Build it with `pipeline/run.sh` (see `pipeline/README.md`).

### Theme flashes on first load
This is expected — the `beforeInteractive` script reads `localStorage` and sets `data-theme`
before hydration. A one-frame flash is normal on cold cache; it disappears after the first visit.
