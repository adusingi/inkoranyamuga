---
type: Runbook
title: RUNBOOK — the Worker on Cloudflare (preview and production)
description: The set-up and the steps in order to put the Rust Worker on Cloudflare as a workers.dev preview, each with the machine, the command, the check and the way back; CPU time, the comparison, the smoke test, a new D1 migration on a deployed Worker, and the way back of the whole Worker.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T10:23:41+09:00" }
---

# RUNBOOK — the Worker on Cloudflare

Do the steps in order. Do not skip a check: when a check fails, stop and
take the way back of that step. The cutover (the route on the domain) is
ticket 07 (`docs/rust-migration/tickets/07-cutover.md`); this runbook
prepares it. Production without a route and the import of the old keys
(Parts B and C) are in `docs/RUNBOOK-CUTOVER.md`. Settings, secrets and
logs of the account part: `docs/RUNBOOK-ACCOUNTS.md`.

## Before you start

**Two machines.** Each command says where it runs:

- **[computer]**: the computer with this repository (Rust of
  `rust-toolchain.toml`, `worker-build`, Node.js 22, `npm install` done in
  `crates/ink-worker`). Commands run in `crates/ink-worker` unless the
  step says otherwise.
- **[server]**: the server of the old site (Docker with the PostgreSQL
  container). You never run a command there by hand in this runbook: the
  commands of [server] run through `ssh` from the computer, so no file
  is left on the server.

**Login.** [computer] `npx wrangler login`, then `npx wrangler whoami`:
it must name the account of the `mobayilo.com` zone.

**Names.**

| | Preview | Production |
| --- | --- | --- |
| Worker | `inkoranyamuga-preview` | `inkoranyamuga` |
| D1 | `inkoranyamuga-preview` | `inkoranyamuga` |
| Address | `https://inkoranyamuga-preview.<account>.workers.dev` | none until ticket 07, then `https://inkoranyamuga.mobayilo.com` |
| Rate-limit namespaces | 2131 to 2137 | 2031 to 2037 |
| `X-Robots-Tag: noindex, nofollow` | every answer of the Worker | never |

`<account>` is the workers.dev subdomain of the account (dashboard:
Workers & Pages, "Your subdomain"). It is not written in the
repository.

**Every command with `--env`.** A command without `--env` uses the local
Worker `inkoranyamuga-local`: it has no workers.dev address and no real
D1 id, so a deploy without `--env` fails or reaches nothing.

## Part A — Preview on workers.dev

### A1. Make the D1 database [computer]

```bash
npx wrangler d1 create inkoranyamuga-preview
```

Copy the `database_id` that it prints into `wrangler.jsonc`,
`env.preview.d1_databases[0].database_id`, in place of
`REPLACE-WITH-THE-PREVIEW-D1-ID`. A D1 id is not a secret; commit it.

- **Check:** `npm run test:config` passes, and
  `npx wrangler d1 info inkoranyamuga-preview` shows the database.
- **Way back:** `npx wrangler d1 delete inkoranyamuga-preview`, and put the
  placeholder back.

### A2. Apply the migrations [computer]

```bash
npx wrangler d1 migrations apply DB --env preview --remote
```

- **Check:** `npx wrangler d1 migrations list DB --env preview --remote`
  says that no migration is left to apply.
- **Way back:** there are no down migrations. Delete the database (A1, way
  back) and start again at A1.

On a D1 that a deployed Worker already uses, a new migration has its own
order: "A new migration", below.

### A3. Seed the dictionary [computer]

```bash
(cd ../.. && cargo xtask seed)
npx wrangler d1 execute DB --env preview --remote --file ../../target/seed/dictionary.sql
```

The seed changes only rows that differ, so a second run is safe. Wrangler
says that a failed file leaves the database as it was before.

- **Check:** A5 (preflight) names the dictionary row as current.
- **Way back:** run the seed again; it is idempotent.

### A4. The address of the preview [computer]

In the shell that you use for the next steps (not in a file of the
repository):

```bash
export PUBLIC_ORIGIN=https://inkoranyamuga-preview.<account>.workers.dev
```

- **Check:** `echo "$PUBLIC_ORIGIN"` shows `https://`, the Worker name and
  the subdomain, without a final `/`.

### A5. Preflight before the first deploy [computer]

```bash
bash scripts/preflight.sh preview --before-first-deploy
```

It only reads (configuration, `SELECT`s in D1). It names each missing
part and the command that fixes it.

- **Check:** the last line is `Ready to deploy preview.`
- **Way back:** nothing changed.

### A6. Deploy [computer]

```bash
npx wrangler deploy --env preview --var "PUBLIC_ORIGIN:$PUBLIC_ORIGIN"
```

**Each deploy of the preview needs `--var PUBLIC_ORIGIN:…`.** Without it
the pages and the agent surface answer 500, and A8 fails.

- **Check:** the output lists the bindings (`DB`, seven `RATE_LIMIT_*`,
  `ROBOTS_NOINDEX`, `PUBLIC_ORIGIN`) and the address of A4.
- **Way back:** `npx wrangler rollback --env preview` (the version before),
  or `npx wrangler delete --env preview` (the whole preview Worker).

### A7. Secrets [computer]

```bash
openssl rand -hex 32 | npx wrangler secret put AUTH_MASTER_KEY --env preview
npx wrangler secret put ZEPTOMAIL_SEND_MAIL_TOKEN --env preview   # the owner types the token
npx wrangler secret put CONTACT_EMAIL --env preview               # the owner types the inbox
bash scripts/preflight.sh preview
```

Each `secret put` makes and deploys a new version of the Worker.

- **Check:** preflight ends with `Ready to deploy preview.`, and A8
  passes. If A8 shows 500 on the pages, deploy again (A6).
- **Way back:** `npx wrangler secret delete <NAME> --env preview`.

### A8. Smoke test [computer]

```bash
bash scripts/smoke.sh "$PUBLIC_ORIGIN" --noindex
```

At most 25 requests, no key, less than one minute. It checks the pages and
their headers, a search, `/api/v1`, MCP, UTCP, the agent card,
`llms.txt`, OpenAPI, the 401 of the legacy routes, 404, static files and
their cache, the origin in canonical links, `robots.txt` and the sitemap,
and `X-Robots-Tag: noindex, nofollow` on each answer of the Worker.

- **Check:** the last line is `All … checks passed: … requests in … s.`
- **Way back:** A6, way back.

**Static files and `noindex`.** The files of `public/` (style sheets,
scripts, fonts, the icon) are served before the Worker runs, so they do
not carry `X-Robots-Tag`. They are not pages, and every page that links
to them is `noindex, nofollow`.

### A9. Real email test, with the owner [computer and the owner's inbox]

No cutover without this (ticket 06). In a browser, on the preview:

1. `/get-api-key`: sign in with the owner's address; the email arrives;
   the 6-digit code signs in.
2. Sign out; sign in again, and use the link of the email (it opens the
   confirm page; click the button).
3. Make a key; it shows once. Use it:
   `curl -H "Authorization: Bearer <key>" "$PUBLIC_ORIGIN/api/terms?q=computer"`
   gives 200.
4. `/contact`: send a message with an address; it arrives in
   `CONTACT_EMAIL`; "Reply" goes to that address. Then on an entry page
   click "Suggest a correction", type a text, wait 3 seconds and send:
   the page says "Thank you", and the email names the entry.

- **Check:** the owner confirms each of the four in writing (ticket 06,
  "Done when").
- **Way back:** revoke the test key on `/get-api-key`.

### A10. CPU time on Cloudflare [computer]

`wrangler tail` streams the events of the Worker; each event has
`cpuTime`, `wallTime` and `outcome`. `scripts/cpu-remote.mjs` sends at
most 25 requests with a probe header, reads only their events (the tail
is filtered on that header), and keeps the path name and the numbers,
never a URL query or a header. No measured path carries a sign-in token.

A new isolate: **a deploy starts a new version, and the first request
after it most likely starts a new isolate of that version.** This is not
proven: Cloudflare can start an isolate before the request (for example
during the TLS handshake), and a request can reach a machine that already
has one. The script calls the first request "new isolate" only when its
wall time is above that of every warm request of the run, because only a
new isolate reads the dictionary from D1; otherwise it says "maybe warm".

For each name (`search`, `page`, `terms`, `translate`, `mcp`, `doc`), two
times:

```bash
npx wrangler deploy --env preview --var "PUBLIC_ORIGIN:$PUBLIC_ORIGIN"
node scripts/cpu-remote.mjs preview "$PUBLIC_ORIGIN" --first terms
```

Then `node scripts/cpu-remote.mjs --summary` prints, for each name, the
median and the maximum CPU time of first and warm requests and the count
of `exceededCpu`. The records are in `.wrangler/cpu-remote/` (ignored by
git).

- **Check:** the target is below 10 ms for every first request (ticket 06,
  "Done when"); otherwise the owner decides.
- **Way back:** nothing changed, except the deploys.

### A11. Comparison with the old site [computer]

Two keys: one of the old site (the owner's key) and one made on the
preview (A9). Type them without an echo, so that they are not in the
shell history:

```bash
read -rs COMPARE_OLD_KEY && export COMPARE_OLD_KEY
read -rs COMPARE_NEW_KEY && export COMPARE_NEW_KEY
python3 -I scripts/compare.py --plan https://inkoranyamuga.mobayilo.com "$PUBLIC_ORIGIN"
python3 -I scripts/compare.py https://inkoranyamuga.mobayilo.com "$PUBLIC_ORIGIN"
```

About 460 requests to each site, one every 2.5 seconds, about 20 minutes.
After an interruption (Ctrl-C, network), run the same command again: it
goes on where it stopped. It stops at the first 401 of a request with a
key and after three server errors in a row; it waits on a 429. The keys
are never printed. `--with-429` adds, at the end, up to 60 requests
without a pause to `/api/domains` on one kept connection for each site,
and compares the bodies of the first 429 of each site; use it once. The
count before the 429 and `Retry-After` are an accepted difference (A3). A
site without a 429 in 60 requests is a real difference, and the output
says so. One connection, because the limits of Cloudflare are
approximate: requests on new connections can pass the limit (`ACCOUNTS.md`,
"Mail limits").

- **Check:** the report `.wrangler/compare/report.md` lists no real
  difference, or the owner accepts each one (ticket 06, "Done when"). The
  report hides the account subdomain.
- **Way back:** nothing changed. Then `unset COMPARE_OLD_KEY COMPARE_NEW_KEY`.

## A new migration (preview and production)

A new file in `migrations/` (for example `0004_passwordless_auth_0_3.sql`
and `0005_contact_sends.sql` of ticket 07, step 3, or `0006_form_sends.sql`
of ticket 10) goes to a D1 that a
deployed Worker already uses. **Migrate first, then deploy**, for each
environment (`<env>` is `preview` or `production`):

```bash
npx wrangler d1 migrations list DB --env <env> --remote    # names the new files
npx wrangler d1 migrations apply DB --env <env> --remote
bash scripts/preflight.sh <env>
npx wrangler deploy --env <env> --var "PUBLIC_ORIGIN:$PUBLIC_ORIGIN"   # production: without --var
bash scripts/smoke.sh "$PUBLIC_ORIGIN"
```

Never change a migration file that a D1 has applied: D1 does not run it
again, so the change never comes there, and a new D1 then gets a
different schema. Add a new file.

- **Check:** `migrations list` says that no migration is left to apply,
  and preflight names each new file as applied before the deploy. After
  the deploy, one sign-in email and one contact message arrive (A9).
- **The wrong order, and what it looks like:** the new Worker on a D1
  without `0004` answers every `POST /sign-in` with 503 "Email
  unavailable" and sends nothing; without `0006` every accepted `POST`
  of `/contact` or of a correction page answers 503 "Your message is not
  sent. Try again in a few minutes." and sends nothing
  (`docs/RUNBOOK-ACCOUNTS.md`, "Daily limits"). Fix: apply the
  migrations at once; no new deploy is needed.
- **Way back:** there are no down migrations. The Worker of before keeps
  working on the migrated D1 (`0004` only adds a column that it does not
  read, `0005` and `0006` only a table; the Worker of before writes to
  `contact_sends` of `0005`, which stays), so `npx wrangler rollback
  --env <env>` is safe after the migration.

## Way back of the whole Worker

| State | Way back |
| --- | --- |
| Preview deployed | `npx wrangler delete --env preview`; `npx wrangler d1 delete inkoranyamuga-preview` |
| Production deployed, no route | `npx wrangler delete --env production`; the old site serves the domain as before |
| Route live (ticket 07) | Delete the route: traffic returns to the old site. Keys made in the Worker after the switch do not exist on the old site. |

## Logs

Workers Logs stay off. `wrangler tail` on production shows request URLs:
use it only through `scripts/cpu-remote.mjs`, whose tail is filtered on
its own probe header and which keeps no URL. Never tail the sign-in paths
(`docs/RUNBOOK-ACCOUNTS.md`, "Logs").
