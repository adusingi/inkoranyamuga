---
type: Runbook
title: RUNBOOK — the Worker on Cloudflare (preview and production)
description: The steps in order to put the Rust Worker on Cloudflare, first as a workers.dev preview and then as the production Worker without a route, each with the machine, the command, the check and the way back; the import of the old API keys with two exports; CPU time, the comparison and the smoke test.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T17:30:00+09:00" }
---

# RUNBOOK — the Worker on Cloudflare

Do the steps in order. Do not skip a check: when a check fails, stop and
take the way back of that step. The cutover (the route on the domain) is
ticket 07 (`docs/rust-migration/tickets/07-cutover.md`); this runbook
prepares it. Settings, secrets and logs of the account part:
`docs/RUNBOOK-ACCOUNTS.md`.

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
4. `/contact`: send a message; it arrives in `CONTACT_EMAIL`; "Reply"
   goes to the address that the form gave.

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
are never printed. `--with-429` adds, at the end, up to 40 requests
without a pause to `/api/domains`, to see both 429 answers; use it once.

- **Check:** the report `.wrangler/compare/report.md` lists no real
  difference, or the owner accepts each one (ticket 06, "Done when"). The
  report hides the account subdomain.
- **Way back:** nothing changed. Then `unset COMPARE_OLD_KEY COMPARE_NEW_KEY`.

## Part B — Production without a route

Nothing is public in this part: production has no workers.dev address,
no preview URLs and no route.

### B1. Make the D1 database [computer]

```bash
npx wrangler d1 create inkoranyamuga
```

Put its id in `env.production.d1_databases[0].database_id` in place of
`REPLACE-WITH-THE-PRODUCTION-D1-ID`, and commit it.

- **Check:** `npm run test:config` passes; `npx wrangler d1 info inkoranyamuga`.
- **Way back:** `npx wrangler d1 delete inkoranyamuga`.

### B2. Migrations and seed [computer]

```bash
npx wrangler d1 migrations apply DB --env production --remote
(cd ../.. && cargo xtask seed)
npx wrangler d1 execute DB --env production --remote --file ../../target/seed/dictionary.sql
bash scripts/preflight.sh production --before-first-deploy
```

- **Check:** preflight ends with `Ready to deploy production.`
- **Way back:** as A2 and A3.

### B3. Deploy and secrets [computer]

```bash
npx wrangler deploy --env production
openssl rand -hex 32 | npx wrangler secret put AUTH_MASTER_KEY --env production
npx wrangler secret put ZEPTOMAIL_SEND_MAIL_TOKEN --env production
npx wrangler secret put CONTACT_EMAIL --env production
bash scripts/preflight.sh production
```

Production takes `PUBLIC_ORIGIN` from `wrangler.jsonc`; do not give
`--var`.

- **Check:** the deploy output lists the bindings and no address;
  `npx wrangler deployments list --env production` shows the deploy;
  preflight ends with `Ready to deploy production.`
- **Way back:** `npx wrangler rollback --env production`, or
  `npx wrangler delete --env production` (nothing routes to it yet).

### B4. Second wall in the zone [dashboard]

The rate limiting rule on `POST /sign-in` and `POST /contact`
(`docs/RUNBOOK-ACCOUNTS.md`, "A second wall"). It must exist before the
route (ticket 07, step 3).

## Part C — Import of the old keys (ticket 07)

Two exports: one before the switch, one directly after it. Between the
first export and the switch, a user can still make or revoke a key on the
old site; the second export closes that gap.

**The time in which a revoked key still works.** A key that a user revokes
on the old site after the first export works in the Worker from the
switch (C6) until the revokes of the second export are in D1 (C9). Before
the switch the old site answers, and it honours the revoke. Do C7 to C9
directly after C6: the time is a few minutes. A key that a user made on
the old site after the first export gives 401 on the Worker until C8.

All files of this part hold addresses and key hashes. They stay in
`~/import` on the computer (mode 0600, made by `umask 077`), never in the
repository (`import-keys` refuses a path in it), and you delete them in
C10.

### C1. The table is empty [computer]

```bash
npx wrangler d1 execute DB --env production --remote --command "SELECT count(*) AS keys FROM api_tokens WHERE app = 'inkoranyamuga'"
```

- **Check:** `keys` is `0`. **If it is not 0, stop:** a key was made in the
  Worker before the import (for example a test). Find out which one, revoke
  or delete it with the owner, and run C1 again.

### C2. First export, over ssh into a file on the computer [server → computer]

Replace `<server>` (the ssh name of the server) and `<db-container>` (the
PostgreSQL container of the old site, `docker ps` on the server).

```bash
umask 077
mkdir -p ~/import
ssh <server> "docker exec <db-container> psql -U postgres -d inkoranyamuga -qXAtc 'SHOW timezone'"
ssh <server> "docker exec -i -e PGOPTIONS='-c datestyle=ISO' <db-container> psql -U postgres -d inkoranyamuga -qX" \
  > ~/import/export-1.csv <<'SQL'
\copy (SELECT key_hash, key_prefix, name, email, created_at, revoked_at FROM api_keys ORDER BY id) TO STDOUT WITH (FORMAT csv, HEADER true)
SQL
```

The CSV goes from `psql` through the ssh connection into the file on the
computer; nothing is written on the server.

- **Check:** the first command prints `UTC` (the old times have no zone;
  if it is not `UTC`, stop). `head -1 ~/import/export-1.csv` is
  `key_hash,key_prefix,name,email,created_at,revoked_at`;
  `ls -l ~/import/export-1.csv` shows `-rw-------`.
- **Way back:** `rm ~/import/export-1.csv`.

### C3. Import and check file [computer]

```bash
(cd ../.. && cargo xtask import-keys ~/import/export-1.csv ~/import/import-1.sql)
```

It writes `import-1.sql` (one `INSERT … ON CONFLICT(digest) DO NOTHING`
per active key) and `import-1.check.sql` (ONE `SELECT` that returns only
counts and row numbers). The report holds counts only. Revoked rows are
not imported.

- **Check:** the report reads `N rows read, M statements written …` with
  the refused rows by reason. Ask the owner about every refused row.

### C4. Run the import [computer]

```bash
npx wrangler d1 execute DB --env production --remote --file ~/import/import-1.sql
```

- **Way back:** `npx wrangler d1 execute DB --env production --remote --command "DELETE FROM api_tokens WHERE app = 'inkoranyamuga'"`
  (C1 showed that the table was empty before).

### C5. Check the import [computer]

```bash
npx wrangler d1 execute DB --env production --remote --json --command "$(cat ~/import/import-1.check.sql)"
```

The check runs with `--command`, because a remote `--file` returns no
rows. It holds addresses and hashes for the time of the command, in the
process list of the computer only.

- **Check:** `expected` equals `M` of C3, `stored_active` equals
  `expected`, and `failed_rows` is empty. A number in `failed_rows` is a
  data row of the export (1 is the first row after the header; the line
  in the file is the number plus 1 when no field holds a line break): its
  key is not stored, or is stored for another address, or is not active.
  Look at that row on the computer only, with the owner, before C6.
- **Way back:** C4, way back.

### C6. The switch

Ticket 07, step 4: the route `inkoranyamuga.mobayilo.com/*`. Go on with
C7 at once.

### C7. Second export, directly after the switch [server → computer]

```bash
ssh <server> "docker exec -i -e PGOPTIONS='-c datestyle=ISO' <db-container> psql -U postgres -d inkoranyamuga -qX" \
  > ~/import/export-2.csv <<'SQL'
\copy (SELECT key_hash, key_prefix, name, email, created_at, revoked_at FROM api_keys ORDER BY id) TO STDOUT WITH (FORMAT csv, HEADER true)
SQL
```

- **Check:** as C2.

### C8. New keys of the second export [computer]

```bash
(cd ../.. && cargo xtask import-keys ~/import/export-2.csv ~/import/import-2.sql)
npx wrangler d1 execute DB --env production --remote --file ~/import/import-2.sql
npx wrangler d1 execute DB --env production --remote --json --command "$(cat ~/import/import-2.check.sql)"
```

Rows of the first import change nothing (`ON CONFLICT DO NOTHING`); new
keys are added.

- **Check:** `failed_rows` is empty. A row can fail only when its owner
  revoked or replaced the key on the new site since C6; ask the owner.

### C9. Revokes of the second export [computer]

```bash
(cd ../.. && cargo xtask import-keys --revokes ~/import/export-2.csv ~/import/revokes-2.sql)
npx wrangler d1 execute DB --env production --remote --file ~/import/revokes-2.sql
npx wrangler d1 execute DB --env production --remote --json --command "$(cat ~/import/revokes-2.check.sql)"
```

`revokes-2.sql` has one `UPDATE` for each revoked row of the export: the
key with the same digest gets the old revoke time, if it is still active.
A second run changes nothing.

- **Check:** `still_active` is `0` and `active_rows` is empty.
- **Way back:** none is needed: these keys are revoked on the old site.

### C10. Delete the files [computer]

```bash
rm ~/import/export-1.csv ~/import/export-2.csv ~/import/*.sql
rmdir ~/import
```

- **Check:** `ls ~/import` says that the folder does not exist.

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
