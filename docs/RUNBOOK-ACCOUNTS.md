---
type: Runbook
title: RUNBOOK — accounts in the Worker (sign-in, keys, contact)
description: Settings, secrets, local set-up, the rules of the import of the old API keys (steps in RUNBOOK-CUTOVER), logs that must stay off for sign-in, and the rate limiting rule in the Cloudflare zone, for the account part of the Rust Worker.
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T17:38:11+09:00" }
---

# RUNBOOK — accounts in the Worker

Behaviour and rules: `crates/ink-worker/ACCOUNTS.md`. The main runbook:
`docs/RUNBOOK.md`.

## Settings and secrets

Never put a real inbox or a secret in the repository, not even as an
example.

| Name | Kind | Value |
|---|---|---|
| `PUBLIC_ORIGIN` | variable | The public `https://` origin; sign-in refuses `http://`. |
| `AUTH_MASTER_KEY` | secret | 64 hexadecimal digits (`openssl rand -hex 32`); a new value ends every sign-in in progress. |
| `ZEPTOMAIL_SEND_MAIL_TOKEN` | secret | The ZeptoMail send token. Without a provider, sign-in and contact answer 503. |
| `CONTACT_EMAIL` | secret | The inbox of the contact form. |
| `EMAIL_FROM`, `EMAIL_FROM_NAME` | variable | In `wrangler.jsonc`: `noreply@mobayilo.com`, `Inkoranyamuga`. |
| `APP_DEPLOYMENT`, `MAILPIT_ENABLED`, `MAILPIT_URL` | variable | Local only: `development`, `true`, `http://127.0.0.1:8025`. Never in production: a missing `APP_DEPLOYMENT` is production, which refuses Mailpit. |

Set a secret with `npx wrangler secret put <NAME> --env <preview|production>`
(from `crates/ink-worker`; `docs/RUNBOOK-CLOUDFLARE.md`, `docs/RUNBOOK-CUTOVER.md`).

## Local set-up

Put the local values of the table, a new `AUTH_MASTER_KEY` and a test
`CONTACT_EMAIL` in `crates/ink-worker/.dev.vars` (git-ignored). Start
`mailpit` (HTTP 8025, SMTP 1025), then `npm run dev`, and open
`https://localhost:8791/get-api-key`. The mails are in
`http://127.0.0.1:8025`. `bash scripts/e2e-accounts.sh` tests all of it
with its own Mailpit (ports 8793 and 18026).

## Import of the old keys

The steps, with the machine of each command, two exports (before and
after the switch) and their checks: `docs/RUNBOOK-CUTOVER.md`, Part C.
The rules that hold for every run:

- Before the import, the count of keys of the app in D1 must be `0`; if
  not, stop.
- `SHOW timezone;` in the old database must say `UTC`, because the old
  times have no zone.
- The export goes over `ssh` straight into a file on the computer with
  the repository; no copy stays on the server.
- `cargo xtask import-keys <export.csv> <out.sql>` writes the import and
  its check (`<out>.check.sql`: one `SELECT` of counts and row numbers of
  the export, never an address, a hint or a hash). `--revokes` writes the
  revokes of a later export and their check. Each file is new, mode 0600,
  and outside the repository; revoked keys are not imported; the report
  holds counts only.
- The check runs with `wrangler d1 execute … --command`: a remote `--file`
  returns no rows. `failed_rows` (or `active_rows` for revokes) must be
  empty.
- Delete every file after the checks.

## Logs: never with the link token

The sign-in link has its token in the query string. Workers Logs stay off
(`wrangler.jsonc`). Do not use `wrangler tail` on the production Worker
for the sign-in paths, and do not make a Logpush job that holds the request
URL or the referrer (for example `ClientRequestURI`,
`ClientRequestReferer`): both show link tokens. The pages send
`Referrer-Policy: strict-origin`, but a log of the request URL itself
still holds the token.

## Daily limits, before the domain goes live

The Worker limits `POST /sign-in` and `POST /contact` per minute, per
client and per IPv6 /48 (`ACCOUNTS.md`). That does not limit a day. Two
changes in the code must be live before the cutover (ticket 07, step 3):

- the update to version 0.3.0 of the shared crates, whose sign-in limits
  count the emails of one network in 24 hours (default 200);
- a daily limit for the messages of the contact form, which those crates
  do not count.

A rate limiting rule in the Cloudflare zone does not replace them. On the
plan of the zone (Free, 2026-12-22) there is one rule for the whole
domain, it matches only the path, it counts single IP addresses for 10
seconds, and it would also act on the other sites of the domain.
