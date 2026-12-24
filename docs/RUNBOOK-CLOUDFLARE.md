---
type: Runbook
title: RUNBOOK — the Worker on Cloudflare (preview and production)
description: The environments of the Rust Worker, and the steps in order to make the workers.dev preview and production from nothing, each with the command, the check and the way back; CPU time, the comparison of two deployments, the smoke test, a new D1 migration on a deployed Worker, new dictionary data, the release of stored form 3, and the way back of a whole environment.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-24T19:23:21+09:00" }
---

# RUNBOOK — the Worker on Cloudflare

Do the steps in order. Do not skip a check: when a check fails, stop and
take the way back of that step. The daily deploy and the roll back of
production are in `docs/RUNBOOK.md`. Settings, secrets and logs of the
account part: `docs/RUNBOOK-ACCOUNTS.md`.

## Before you start

Every command runs in `crates/ink-worker` (after `npm ci`) unless the
step says otherwise. Log in with `npx wrangler login`; then
`npx wrangler whoami` must name the account of the `mobayilo.com` zone.

**Names.**

| | Preview | Production |
| --- | --- | --- |
| Worker | `inkoranyamuga-preview` | `inkoranyamuga` |
| D1 | `inkoranyamuga-preview` | `inkoranyamuga` |
| Address | `https://inkoranyamuga-preview.<account>.workers.dev` | `https://inkoranyamuga.mobayilo.com` (route) |
| Rate-limit namespaces | 2131 to 2137 | 2031 to 2037 |
| `X-Robots-Tag: noindex, nofollow` | every answer of the Worker | never |

`<account>` is the workers.dev subdomain of the account (dashboard:
Workers & Pages); it is not in the repository. **Give `--env` to every
command:** without it, Wrangler uses the local Worker
`inkoranyamuga-local`, which has no address and no real D1 id.

## Part A — Preview on workers.dev

### A1. Make the D1 database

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

### A2. Apply the migrations

```bash
npx wrangler d1 migrations apply DB --env preview --remote
```

- **Check:** `npx wrangler d1 migrations list DB --env preview --remote`
  says that no migration is left to apply.
- **Way back:** there are no down migrations. Delete the database (A1, way
  back) and start again at A1. A D1 in use: "A new migration", below.

### A3. Seed the dictionary

```bash
(cd ../.. && cargo xtask seed)
npx wrangler d1 execute DB --env preview --remote --file ../../target/seed/dictionary.sql
```

- **Check:** A5 (preflight) names the dictionary row as current.
- **Way back:** run the seed again; it changes only rows that differ.

### A4. The address of the preview

In the shell of the next steps (not in a file of the repository):

```bash
export PUBLIC_ORIGIN=https://inkoranyamuga-preview.<account>.workers.dev
```

- **Check:** `echo "$PUBLIC_ORIGIN"` shows `https://`, the Worker name and
  the subdomain, without a final `/`.

### A5. Preflight before the first deploy

```bash
bash scripts/preflight.sh preview --before-first-deploy
```

It only reads. It names each missing part and the command that fixes it.

- **Check:** the last line is `Ready to deploy preview.`
- **Way back:** nothing changed.

### A6. Deploy

```bash
npx wrangler deploy --env preview --var "PUBLIC_ORIGIN:$PUBLIC_ORIGIN"
```

**Each deploy of the preview needs `--var PUBLIC_ORIGIN:…`.** Without it
the pages and the agent surface answer 500, and A8 fails.

- **Check:** the output lists the bindings (`DB`, seven `RATE_LIMIT_*`,
  `ROBOTS_NOINDEX`, `PUBLIC_ORIGIN`) and the address of A4.
- **Way back:** `npx wrangler rollback --env preview` (the version before),
  or `npx wrangler delete --env preview` (the whole preview Worker).

### A7. Secrets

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

### A8. Smoke test

```bash
bash scripts/smoke.sh "$PUBLIC_ORIGIN" --noindex
```

At most 25 requests, no key, less than one minute. It checks the pages and
their headers, a search, `/api/v1`, MCP, one A2A tool call and one A2A
text message, UTCP, the agent card (with its `/a2a` address),
`llms.txt`, OpenAPI, the 401 of the legacy routes, 404, static files and
their cache, the origin in canonical links, `robots.txt` and the sitemap,
and `X-Robots-Tag: noindex, nofollow` on each answer of the Worker.

- **Check:** the last line is `All … checks passed: … requests in … s.`
- **Way back:** A6, way back.

The static files of `public/` are served before the Worker runs, so they
do not carry `X-Robots-Tag`; every page that links to them is `noindex`.

### A9. Real email test, with the owner

Do this before production uses a change of sign-in, keys or mail. In a
browser, on the preview:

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

- **Check:** the owner confirms each of the four in writing.
- **Way back:** revoke the test key on `/get-api-key`.

### A10. CPU time on Cloudflare

`scripts/cpu-remote.mjs` sends at most 25 requests with a probe header,
reads only their events from `wrangler tail` (`cpuTime`, `wallTime`,
`outcome`), and keeps the path name and the numbers, never a URL query or
a header.

A deploy starts a new version, and the first request after it most
likely starts a new isolate (not proven). The script calls the first
request "new isolate" only when its wall time is above that of every warm
request of the run; otherwise it says "maybe warm".

For each name (`search`, `page`, `terms`, `translate`, `mcp`, `a2a`, `doc`), two
times:

```bash
npx wrangler deploy --env preview --var "PUBLIC_ORIGIN:$PUBLIC_ORIGIN"
node scripts/cpu-remote.mjs preview "$PUBLIC_ORIGIN" --first terms
```

Then `node scripts/cpu-remote.mjs --summary` prints, for each name, the
median and the maximum CPU time of first and warm requests and the count
of `exceededCpu`. The records are in `.wrangler/cpu-remote/` (ignored by
git).

- **Check:** the target is below 10 ms for every first request; otherwise
  the owner decides.
- **Way back:** nothing changed, except the deploys.

### A11. Comparison of two deployments

`scripts/compare.py` sends the same requests to two sites and compares
the answers; for example production and the preview before a release.
Give a key of each site without an echo, so that they are not in the
shell history:

```bash
read -rs COMPARE_OLD_KEY && export COMPARE_OLD_KEY   # the key of the first site
read -rs COMPARE_NEW_KEY && export COMPARE_NEW_KEY   # the key of the second site
python3 -I scripts/compare.py --plan https://inkoranyamuga.mobayilo.com "$PUBLIC_ORIGIN"
python3 -I scripts/compare.py https://inkoranyamuga.mobayilo.com "$PUBLIC_ORIGIN"
```

About 460 requests to each site, one every 2.5 seconds, about 20 minutes.
After an interruption, run the same command again: it goes on where it
stopped. It stops at the first 401 of a request with a key and after
three server errors in a row; it waits on a 429. The keys are never
printed. `--with-429` also compares the first 429 of each site.

- **Check:** the report `.wrangler/compare/report.md` lists no real
  difference, or the owner accepts each one. The report hides the account
  subdomain.
- **Way back:** nothing changed. Then `unset COMPARE_OLD_KEY COMPARE_NEW_KEY`.

## Part B — Production from nothing

Only when the production D1 or Worker is gone. Production has no
workers.dev address and no preview URLs; its route is in `wrangler.jsonc`.

### B1. D1, migrations and seed

```bash
npx wrangler d1 create inkoranyamuga
npx wrangler d1 migrations apply DB --env production --remote
(cd ../.. && cargo xtask seed)
npx wrangler d1 execute DB --env production --remote --file ../../target/seed/dictionary.sql
bash scripts/preflight.sh production --before-first-deploy
```

Put the new `database_id` in `env.production.d1_databases[0].database_id`
before the second command, and commit it. The Workers Free plan permits
10 D1 databases in an account.

- **Check:** `npm run test:config` passes; preflight ends with
  `Ready to deploy production.`
- **Way back:** `npx wrangler d1 delete inkoranyamuga`.

### B2. Deploy and secrets

```bash
npx wrangler deploy --env production
openssl rand -hex 32 | npx wrangler secret put AUTH_MASTER_KEY --env production
npx wrangler secret put ZEPTOMAIL_SEND_MAIL_TOKEN --env production   # the owner types the token
npx wrangler secret put CONTACT_EMAIL --env production               # the owner types the inbox
bash scripts/preflight.sh production
bash scripts/smoke.sh https://inkoranyamuga.mobayilo.com
```

What a new `AUTH_MASTER_KEY` changes: `docs/RUNBOOK-ACCOUNTS.md`.

- **Check:** preflight ends with `Ready to deploy production.`; the smoke
  test passes; the owner does one sign-in, makes one key and sends one
  contact message (A9, on the domain).
- **Way back:** `npx wrangler rollback --env production`.

## A new migration (preview and production)

A new file in `migrations/` (for example `0004_passwordless_auth_0_3.sql`,
`0005_contact_sends.sql` or `0006_form_sends.sql`) goes to a D1 that a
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
- **The wrong order:** a Worker on a D1 without its migration answers
  503 and sends nothing: on `POST /sign-in` without `0004`, on `/contact`
  and the correction pages without `0006` (`docs/RUNBOOK-ACCOUNTS.md`,
  "Daily limits"). Fix: apply the migrations at once; no new deploy is
  needed.
- **Way back:** there are no down migrations. The Worker of before keeps
  working on the migrated D1 (`0004` only adds a column that it does not
  read, `0005` and `0006` only a table; the Worker of before writes to
  `contact_sends` of `0005`, which stays), so `npx wrangler rollback
  --env <env>` is safe after the migration.

## New dictionary data (preview and production)

A change of `data/dictionary.json` (for example ticket 18: 1,624 entries
instead of 1,356, and synonyms in the search) goes to a D1 that a
deployed Worker already uses. **Seed first, then deploy**, for each
environment:

```bash
bash scripts/live-reads-seed.sh origin/main    # from the repository root; no Cloudflare call
(cd ../.. && cargo xtask seed)
npx wrangler d1 execute DB --env <env> --remote --file ../../target/seed/dictionary.sql
bash scripts/preflight.sh <env>
npx wrangler deploy --env <env> --var "PUBLIC_ORIGIN:$PUBLIC_ORIGIN"   # production: without --var
bash scripts/smoke.sh "$PUBLIC_ORIGIN"
```

Between the seed and the deploy, the Worker of before reads the new
data. `scripts/live-reads-seed.sh` proves that it can: it reads the seed
of this checkout with the `ink-core` of the live code (default
`origin/main`) and checks every Entry ID and some searches. Run it before
the seed; if it fails, the stored form changed and the release needs
another order.

- **Check:** preflight names the dictionary rows as current, with the
  number of entries of the data; the home page shows that number.
- **In the minutes between:** the Worker of before shows the new entries
  and headwords; its search does not yet compare the synonyms by
  similarity.
- **Way back:** `npx wrangler rollback --env <env>` (the Worker of before
  reads the new data). To bring back the old data, check out the old
  commit and seed again: the seed deletes the entries that are not in
  its file.

## Stored form 3 (ticket 22, once for each environment)

The Worker of ticket 22 reads the index in stored form 3
(`ink-index/3|`), through the row `form = 3` of the new table
`dictionary_forms` (`migrations/0007_dictionary_forms.sql`). The Workers
before it read only form 2, through `dictionary_current`. Since ticket 22
the seed writes **both forms of the same data**: the form 2 statements
are the ones of before, byte for byte, so the live Worker keeps reading
what it reads now. **Migrate, seed, then deploy**:

```bash
bash scripts/live-reads-seed.sh origin/main    # from the repository root; no Cloudflare call
npx wrangler d1 migrations apply DB --env <env> --remote          # 0007: one new, empty table
(cd ../.. && cargo xtask seed)
npx wrangler d1 execute DB --env <env> --remote --file ../../target/seed/dictionary.sql
bash scripts/preflight.sh <env>    # names both rows: form 2 and form 3
npx wrangler deploy --env <env> --var "PUBLIC_ORIGIN:$PUBLIC_ORIGIN"   # production: without --var
bash scripts/smoke.sh "$PUBLIC_ORIGIN"
```

- **Check:** preflight says "the dictionary rows are version … and its
  form 2 …"; the seed report names both versions ("data version" is form
  3, "form 2 version … in … chunks"). On data that D1 already has, the
  seed writes about 10 rows: the pieces of form 3 and its row.
- **Between the steps:** the migration only adds a table, and the seed
  changes no row that the live Worker reads, so the site works the same
  until the deploy.
- **The wrong order:** a Worker of ticket 22 on a D1 without the row of
  form 3 (no migration or no new seed) answers every dictionary request
  with the generic error 500 (log: "no dictionary version is current").
  Preflight stops the deploy before that. Fix: migrate and seed at once;
  no new deploy is needed.
- **Way back:** `npx wrangler rollback --env <env>` is safe at every step:
  the Worker of before reads form 2, which the seed keeps.
  A later ticket can stop writing form 2, when no rollback to a Worker
  before ticket 22 is wanted any more.

## Way back of a whole environment

| State | Way back |
| --- | --- |
| Preview deployed | `npx wrangler delete --env preview`; `npx wrangler d1 delete inkoranyamuga-preview` |
| Production | `npx wrangler rollback --env production` (`docs/RUNBOOK.md`, "Roll back"). Never delete the production Worker or its D1: the keys and the sign-in data are only there, and there is no backup. |

## Logs

Workers Logs stay off. `wrangler tail` on production shows request URLs:
use it only through `scripts/cpu-remote.mjs`, whose tail is filtered on
its own probe header and which keeps no URL. Never tail the sign-in paths
(`docs/RUNBOOK-ACCOUNTS.md`, "Logs").
