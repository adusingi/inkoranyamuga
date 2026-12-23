---
type: Runbook
title: RUNBOOK — Inkoranyamuga
description: The entry page of the operation of the Rust Worker - ports, local run, tests, deploy to production, roll back, new dictionary data, the DNS record that must stay, and where the other runbooks are.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T09:57:56+09:00" }
---

# RUNBOOK — Inkoranyamuga

The site is one Cloudflare Worker in Rust (`crates/ink-worker`) with one
D1 database. This page holds the daily operation. The other runbooks:

| Runbook | What it holds |
| --- | --- |
| [RUNBOOK-CLOUDFLARE.md](RUNBOOK-CLOUDFLARE.md) | The environments, a preview from nothing, production from nothing, a new D1 migration, the checks before and after a deploy, CPU time on Cloudflare |
| [RUNBOOK-ACCOUNTS.md](RUNBOOK-ACCOUNTS.md) | Sign-in, keys and contact: settings, secrets, local Mailpit, logs, daily limits |

Commands run in `crates/ink-worker` unless the step says otherwise.

## Ports

| Service | Port |
| --- | --- |
| `npm run dev` (Worker, local D1) | https://localhost:8791 (self-signed) |
| `scripts/e2e.sh`, `scripts/e2e-agent.sh` | 8791, inspector 9231 |
| `scripts/e2e-accounts.sh`, `scripts/accounts-browser.sh` | 8793, inspector 9233; Mailpit 18026 (HTTP) and 11026 (SMTP) |
| Mailpit for `npm run dev` | 8025 (HTTP), 1025 (SMTP) |

## Local run and tests

The steps are in the [README](../README.md): `npm ci`,
`npm run migrate:local`, `npm run seed:local`, `npm run dev`; then the
tests. `crates/ink-worker/README.md` describes each test script.

- The agent surface and the pages need the variable `PUBLIC_ORIGIN`;
  `npm run dev` passes `https://localhost:8791`. Without it these paths
  answer 500 and the log says `PUBLIC_ORIGIN: Missing`.
- A running isolate keeps the dictionary that it loaded. After a new seed,
  restart `npm run dev`.

## Deploy to production

Production is the environment `production` of `wrangler.jsonc`: the
Worker `inkoranyamuga`, the D1 `inkoranyamuga`, and the route
`inkoranyamuga.mobayilo.com/*`. CI does not deploy; a person deploys from
a computer that is logged in to Wrangler (`npx wrangler whoami` names the
account of the `mobayilo.com` zone).

1. Merge into `development`; CI is green. `main` is a fast-forward of
   `development`.
2. If the change adds a file to `migrations/`, apply it first:
   [RUNBOOK-CLOUDFLARE.md](RUNBOOK-CLOUDFLARE.md), "A new migration".
3. Deploy:

   ```bash
   bash scripts/preflight.sh production
   npx wrangler deploy --env production
   bash scripts/smoke.sh https://inkoranyamuga.mobayilo.com
   ```

   Production takes `PUBLIC_ORIGIN` from `wrangler.jsonc`; do not give
   `--var`.

- **Check:** preflight ends with `Ready to deploy production.`; the smoke
  test ends with `All … checks passed`.
- **The Workers Free plan.** The first request of a new isolate can take
  more than 10 ms of CPU time. After each release, read the CPU time of
  the Worker in the Cloudflare analytics (median, 99th percentile, and
  requests that Cloudflare stopped). A stopped request of a visitor is a
  reason to ask the owner for the paid plan.

## Roll back

```bash
npx wrangler deployments list --env production
npx wrangler rollback --env production            # the version before
npx wrangler rollback <version-id> --env production
```

A rollback changes only the code, not D1. A version older than a
migration must work on the migrated D1; "A new migration" in
[RUNBOOK-CLOUDFLARE.md](RUNBOOK-CLOUDFLARE.md) keeps that true. There is
no older site to go back to.

## The DNS record that must stay

`inkoranyamuga.mobayilo.com` has a DNS record in the `mobayilo.com` zone
that is **proxied** (orange cloud). It must stay, and it must stay
proxied: a Worker route runs only for a name whose record goes through
the Cloudflare proxy. If the record goes, or becomes "DNS only", the
Worker no longer gets the requests of the name. The route is in
`wrangler.jsonc`, so each deploy sets it again.

## New dictionary data

1. Build `data/dictionary.json` again (`pipeline/README.md`) and commit it.
2. Seed, then deploy, so that new isolates load the new data:

   ```bash
   (cd ../.. && cargo xtask seed)
   npx wrangler d1 execute DB --env production --remote --file ../../target/seed/dictionary.sql
   npx wrangler deploy --env production
   ```

The seed writes only changed rows, so a second run changes nothing. A
change of the stored form of the index (`ink-index/<n>`) needs more care:
a new isolate of the old code refuses the new form. Seed and deploy it
together, and plan the order before (for example a second current row for
the new form, which the old code does not read).

## Logs

Workers Logs stay off. `wrangler tail` on production shows request URLs,
and the sign-in link has a token in its URL: use the tail only through
`scripts/cpu-remote.mjs` ([RUNBOOK-ACCOUNTS.md](RUNBOOK-ACCOUNTS.md),
"Logs").

## Common problems

| Problem | Fix |
| --- | --- |
| Pages and `/api/v1` answer 500, log `PUBLIC_ORIGIN: Missing` | Give `--var PUBLIC_ORIGIN:…` (local, preview); production has it in `wrangler.jsonc` |
| Sign-in or contact answer 503 "Email unavailable" | A missing migration, or mail settings: [RUNBOOK-ACCOUNTS.md](RUNBOOK-ACCOUNTS.md) |
| The local search is empty | `npm run migrate:local` and `npm run seed:local`, then restart `npm run dev` |
| `worker-build: command not found` | `cargo install worker-build@0.9.0 --locked` |
