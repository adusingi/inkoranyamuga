---
type: Runbook
title: RUNBOOK — accounts in the Worker (sign-in, keys, contact)
description: Settings, secrets, local set-up, the rules of the import of the old API keys (steps in RUNBOOK-CUTOVER), logs that must stay off for sign-in, and the daily limits with their D1 migrations, for the account part of the Rust Worker.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T10:23:41+09:00" }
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
| `AUTH_MASTER_KEY` | secret | 64 hexadecimal digits (`openssl rand -hex 32`); a new value ends every sign-in in progress and starts the daily limits again. The message form (`/contact` and the correction pages) derives its stamp key from it too (kit crate `forms`): without it, the form answers 503 and sends nothing; a new value makes the stamps of open pages not valid (the visitor sends again). |
| `ZEPTOMAIL_SEND_MAIL_TOKEN` | secret | The ZeptoMail send token. Without a provider, sign-in and contact answer 503. |
| `CONTACT_EMAIL` | secret | The inbox of the message form (contact and corrections). |
| `EMAIL_FROM`, `EMAIL_FROM_NAME` | variable | In `wrangler.jsonc`: `noreply@mobayilo.com`, `Inkoranyamuga`. |
| `APP_DEPLOYMENT`, `MAILPIT_ENABLED`, `MAILPIT_URL` | variable | Local only: `development`, `true`, `http://127.0.0.1:8025`. Never in production: a missing `APP_DEPLOYMENT` is production, which refuses Mailpit. |

Set a secret with `npx wrangler secret put <NAME> --env <preview|production>`
(from `crates/ink-worker`; `docs/RUNBOOK-CLOUDFLARE.md`, `docs/RUNBOOK-CUTOVER.md`).

### The log line "mail settings not valid"

`sign-in: mail settings not valid` or `message form: mail settings not valid`
means that a mail setting is present, but `mail-delivery` refuses it
(`MailTransport::from_vars`). Sign-in and contact then answer 503 "Email
unavailable" and send nothing; ZeptoMail gets no request. The line never
shows a value. Check, in this order:

1. `ZEPTOMAIL_SEND_MAIL_TOKEN`: the "Send Mail" token as ZeptoMail shows
   it, with or without the leading `Zoho-enczapikey `. Allowed: 16 to 512
   bytes of ASCII letters, digits and `_ - . + /`, and one or two `=` only
   at the end. No quotes, and no space or line break inside it. (Before
   kit 0.3.1 a token that ends with `=` was refused; that stopped the first
   email test of the preview.) Put it again with `wrangler secret put`.
2. `EMAIL_FROM` and `EMAIL_FROM_NAME` in `wrangler.jsonc`: a valid sender
   address, and a name of at most 80 bytes without a line break or an
   invisible character.
3. Mailpit in a deployed Worker: `MAILPIT_ENABLED` or `MAILPIT_URL` set
   without `APP_DEPLOYMENT=development` is refused. Remove them.

`wrangler secret put` makes a new version of the Worker and deploys it at
once (Cloudflare documentation, "Secrets"); a change of `wrangler.jsonc`
needs `wrangler deploy`. Then send one sign-in email to test.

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
client and per IPv6 /48 (`ACCOUNTS.md`). Since ticket 07, step 3 it also
limits the day, in D1, for all Cloudflare locations together:

- **Sign-in** (kit 0.3.0, `passwordless-auth`): 200 emails a day for one
  network (an IPv6 /48, or one IPv4 address), with the limits per client
  and per address of before.
- **Messages** (ticket 10, kit crate `forms`): `/contact` and the
  correction pages together, 30 messages a day for one client, 60 for one
  network, 200 for the whole site (`src/account/message.rs`, table
  `form_sends`).

They need the D1 migrations `0004_passwordless_auth_0_3.sql` (the network
column of the kit) and `0006_form_sends.sql` (the table of `forms`).
`0005_contact_sends.sql` (the limit of before ticket 10) stays: the Worker
of before writes to it during a deploy, and the cron still prunes it; a
later migration removes it. **Apply them before the deploy of this code**, on the
preview and on production: `docs/RUNBOOK-CLOUDFLARE.md`, "A new
migration". Never change an applied migration file: D1 does not run it
again; add a new file.

**What the wrong order looks like.** A Worker of this code on a D1
without `0004`: every `POST /sign-in` answers 503 "Email unavailable",
stores nothing and sends nothing. Without `0006`: every accepted message
answers 503 "Your message is not sent. Try again in a few minutes." and
sends nothing. The Worker logs `send limit: storage failed` and
`message form: storage failed` (Workers Logs are off; these lines show
only in `wrangler dev`). Fix: apply the migrations; no new deploy is
needed. The other order is safe: the Worker of before keeps working on
the migrated D1 (its sends get no network, so for 24 hours the network
limit counts only the sends of the new Worker).

A rate limiting rule in the Cloudflare zone does not replace them. On the
plan of the zone (Free, 2026-12-22) there is one rule for the whole
domain, it matches only the path, it counts single IP addresses for 10
seconds, and it would also act on the other sites of the domain.
