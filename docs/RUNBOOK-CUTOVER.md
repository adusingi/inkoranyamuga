---
type: Runbook
title: RUNBOOK — production Worker and import of the old keys
description: The steps in order to put the production Worker on Cloudflare without a route, and to import the old API keys with two exports, one before and one after the switch, each with the machine, the command, the check and the way back.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T23:14:20+09:00" }
---

# RUNBOOK — production Worker and import of the old keys

Do the steps in order, after Part A of `docs/RUNBOOK-CLOUDFLARE.md`
(preview). Its "Before you start" holds here too: the two machines, the
login, the names, and `--env` on every command. When a check fails, stop
and take the way back of that step. The steps of ticket 07
(`docs/rust-migration/tickets/07-cutover.md`) point to these parts.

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
- **Way back:** as A2 and A3 of `docs/RUNBOOK-CLOUDFLARE.md`.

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

### B4. Daily limits [computer]

The daily limits of `docs/RUNBOOK-ACCOUNTS.md` ("Daily limits") must be
in the deployed version before the route (ticket 07, step 3). They need
the migrations `0004_passwordless_auth_0_3.sql` and
`0005_contact_sends.sql`. A new production D1 gets them in B2, before the
first deploy. A production D1 made before them: "A new migration" of
`docs/RUNBOOK-CLOUDFLARE.md` (migrate first, then deploy).

- **Check:** preflight names `0004` and `0005` as applied; one real
  sign-in email and one contact message arrive. A 503 "Email
  unavailable" on sign-in or contact means the wrong order: apply the
  migrations (no new deploy).
- **Way back:** `npx wrangler rollback --env production`; the Worker of
  before works on the migrated D1.

After the route is live, the same order holds for each new migration:
the old version keeps serving until the deploy, so it must work on the
migrated D1.

## Part C — Import of the old keys (ticket 07)

**Not used:** the only active keys of the old site belong to the owner, who makes a new key
(ticket 07, "Decisions of the owner"). Only C6 is done.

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
