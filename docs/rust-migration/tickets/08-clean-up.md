---
type: Ticket
title: "08 — Remove the old stack"
description: Remove Next.js, PostgreSQL, Drizzle, WorkOS and Docker after the old site is gone, and update the documents.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["07"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T10:20:29+09:00" }
---

# 08 — Remove the old stack

Part of [the map](../map.md).

## Scope

- Remove the Next.js app, Drizzle, WorkOS, Docker and Compose files, and the settings that belong to them.
- Rewrite README, RUNBOOK, HANDOFF, PLANNING and TASKS for the new system.
- The key import tool (`cargo xtask import-keys`) and its runbook steps go too: nobody needs them after the cutover.
- The owner destroys the old site on Dokploy before this ticket (ticket 07, step 6). There is no backup, by decision of the owner.

## Done when

- [x] No file names WorkOS, Drizzle or Dokploy, except as history
- [x] A new contributor can run the project with the README only

## Outcome

Branch `feat/clean-up` (2026-12-23). No product code of `ink-core`, `ink-tools` or `ink-worker`
changed, so no deploy follows: the release Wasm is byte for byte the same as before
(`index_bg.wasm` 1,374,287 B, 509,254 B gzip -9, same SHA-256, before and after).

**Removed.** `src/`, root `public/`, `drizzle/`, `drizzle.config.ts`, `next.config.ts`,
`components.json`, `postcss.config.mjs`, `Dockerfile`, `.dockerignore`, both compose files,
`infra/`, `scripts/seed.ts`, `scripts/check-and-seed.ts`, `scripts/entrypoint.sh`,
`scripts/db-init.sql`, `scripts/golden/` (it ran the TypeScript code on PostgreSQL),
`scripts/recorded/record.py` (it recorded the old site; run now, it would record the Worker
itself), `.env.example`, `.env.production.example`, the root `package.json`, `pnpm-lock.yaml`,
`pnpm-workspace.yaml`, `tsconfig.json`, `eslint.config.mjs`; `cargo xtask import-keys` with
`import.rs`, `revoke.rs`, `check.rs`, `csv.rs` and their tests (`sql.rs` stays: the seed uses
it); xtask no longer depends on `ink-worker` or `api-tokens`; `e2e_accounts/import_check.sh`;
`docs/RUNBOOK-CUTOVER.md`; the CI jobs "Detect changes" and "Typecheck, lint, build".

**Kept, and why.** The golden data (`crates/ink-core/tests/golden/search.json`,
`src/pg_ctype_tables.rs`) and `crates/ink-worker/tests/recorded/production.json`; their READMEs
say that the code of the tag `nextjs-final` made them. `scripts/bench-wasm.mjs`: it runs the
ink-core benchmark. The root ESLint was the only lint of the JavaScript of `ink-worker`: it
moved to `crates/ink-worker/eslint.config.mjs` (`@eslint/js` recommended, plus the two rules of
the old config that it lacks, `no-array-constructor` and `no-unused-expressions`; browser
globals for `public/assets/js`, Node.js for the scripts, both for the browser tests), runs as
`npm run lint`, and is a step of the CI job `worker-build`. The job keeps its name, in case a
branch rule requires it. `.gitignore` keeps `.env*` and `*.pem`, and adds `.dev.vars*`
(Wrangler also reads `.dev.vars.<environment>`).

**Key rows.** Section 5 of `e2e-accounts.sh` now writes a key row with the statement of
`api_tokens::sql::import` straight into D1, with an old creation time, and checks that the key
works, that its owner sees it with its UTC date, and that another address does not. No table
and no key format changed.

**Documents.** README rewritten (no `generated` line). `RUNBOOK.md` is the short entry page:
ports, deploy to production, roll back, the DNS record that must stay proxied, new data, logs.
`RUNBOOK-CLOUDFLARE.md` keeps the preview, takes "production from nothing" from the cutover
runbook, and compares two deployments in place of the old site. `RUNBOOK-ACCOUNTS.md` loses
the import. HANDOFF, PLANNING and TASKS are new and short; PRD lost only false statements.

**README test.** A clone of the branch into a new empty folder; then, as the README says:
`npm ci`, `npm run migrate:local`, `npm run seed:local`, `npm run dev` (ready in 24 s; `/`,
an entry page, `/api-docs`, `/get-api-key`, `/llms.txt` 200; `/api/v1/terms?q=computer`
answers; `/api/terms` 401); then fmt, clippy, 232 tests, lint, `test:config` (17),
`test:scripts`, `e2e.sh` (74), `e2e-agent.sh` (77, 2, 49, 49). Nothing had to change.

**Checks** (worktree): fmt; clippy native and wasm32 with `-D warnings`; workspace tests 232
(251 before; the 19 removed are the import tests); `cargo audit` (exit 0, one allowed warning
that was there before: chrono unmaintained); `cargo deny check` ok; `npm run lint`;
`test:config` 17 of 17; `test:scripts`; `e2e.sh` 74; `e2e-agent.sh` 77; `accounts-browser.sh`
116 checks and 35 browser tests; dry-run of preview and production (1,388.92 KiB, gzip
515.42 KiB); `actionlint`; the OKF validator on each changed document.

**Remaining names** (`git grep -il 'workos\|drizzle\|dokploy\|next\.js'`): the tickets,
reviews, map and index of `docs/rust-migration` (history); `README.md` (the one history
paragraph); and comments in code that say what the port keeps from the old app:
`crates/ink-core/Cargo.toml` (description), `crates/ink-core/src/lib.rs`, nine files of
`crates/ink-worker/src`, `crates/ink-worker/tests/routes.rs`, and six CSS files of
`crates/ink-worker/public/assets/css`. These are product code and assets: a change of a CSS
comment changes the asset hash. They stay until a ticket that may change them.

CTO review: the changes read, and all checks run again with the same results (232 tests, 74, 77 and 116
end-to-end checks, 35 browser tests). `main` has no branch protection, so no required check names a
removed job.
