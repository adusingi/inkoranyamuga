---
type: Ticket
title: "05 — Accounts, API keys and contact form"
description: Sign-in with the kit, self-service API keys, import of the old keys with their owners, and the contact form.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["03", "04"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T16:46:26+09:00" }
---

# 05 — Accounts, API keys and contact form

Part of [the map](../map.md).

## Scope

- Sign-in with `passwordless-auth`, `passwordless-email` and `mail-delivery`, as in the starter: 6-digit code and link. No WorkOS code or setting.
- The account is the email address, trimmed and in lowercase.
- `/get-api-key`: a signed-in user sees the keys of the address (first characters, dates), makes a key, which is shown once and not sent by email, and revokes a key. A new key replaces the active ones.
- `xtask import-keys` reads a private export of the old `api_keys` table and writes SQL for D1. It applies the same address rule, refuses a row without the `ink_live_` prefix or a 64-digit hash, keeps two active keys of one address, takes only active rows (the kit import has no revoked state, so a revoked row would become active again), refuses a key that does not have the exact shape of the kit parser, can run twice, and prints counts only. The export file is never in the repository.
- `last_used_at` is written at most once an hour for each key.
- After an unknown outcome of a key creation (lost reply), the page says that a key was maybe made and shows the list; it does not make a second key by itself (kit README of `api-tokens`, step 4).
- Contact form with reply-to, checks and a send limit. Subjects and fields as today. Sender `noreply@mobayilo.com`, sender name `Inkoranyamuga`. The visitor's address is put in lowercase for the reply-to, because `mail-delivery` refuses capital letters. The visitor's name is in the subject: remove the characters that the display-text rule of `mail-delivery` refuses and limit the length, so that a pasted invisible character does not lose the message.

## Done when

- [x] An end-to-end script with Mailpit covers sign-in by code and by link, make, use, replace and revoke a key, sign-out and the contact form
- [x] An imported key works on `/api/terms`; its owner signs in and sees it; another address does not see it
- [x] A fresh agent reviewed the product part of sign-in and keys, and the fixes

## Outcome

Branch `feat/accounts`. Details: `crates/ink-worker/ACCOUNTS.md`; set-up,
settings, secrets, the import and its check: `docs/RUNBOOK-ACCOUNTS.md`.

- **Sign-in** with `passwordless-auth`, `passwordless-email` and
  `mail-delivery` (tag `v0.2.0`): 6-digit code and link, `/sign-in`,
  `/sign-in/code`, `/sign-in/link` (confirm page and `POST`),
  `/sign-out` (also "Sign out everywhere": one batch of
  `sql::retire_principal_sessions`; API keys keep working). Order: site limit, `PUBLIC_ORIGIN`, same-origin check,
  body limit, CSRF where there is a session. `RATE_LIMIT_SIGN_IN`
  (10 a minute, namespace 2036) before any D1 write, then
  `RATE_LIMIT_MAIL_NETWORK` (30 a minute for each IPv6 /48, 2037,
  shared with contact; a request refused by the first limit does not
  count). Every answer of an account path, 405/413/429/500 too, gets
  `Referrer-Policy: strict-origin` and `no-store` in one place
  (`views::finish`). Email button and link colour `#15803d` (5.0:1). An unknown send
  outcome keeps the pending cookie and says that the email may not arrive.
- **Keys** on `/get-api-key`: list (name, hint, created, last used,
  revoked), create with `CreateMode::Replace` and a `seen` guard against
  a form loaded again, revoke of the account's keys only; `last_used_at`
  with `sql::touch` in `wait_until`, only after a 2xx answer, on the
  legacy routes and the agent surface. A key is shown only while the list
  after the create has it active, with a copy button (absent without JS;
  then Ctrl/Cmd+A selects the key).
- **Contact** as today (fields, checks, subjects, success text, purpose
  `api_key_rotation`), HTML and text parts, reply-to in lower case, a
  cleaned name in the subject, `RATE_LIMIT_CONTACT` (5 a minute, 2035);
  "maybe sent" after an unknown outcome.
- **`cargo xtask import-keys`**: CSV of psql `\copy`, rules of the
  ticket, `sql::import`, counts only, a new output file of mode 0600
  outside the repository. `Debug` of `ContactForm` and of the import
  shows lengths and counts only.
- Phone header: "Get API Key" stays on a phone; the footer links to
  Contact. Cron for `sql::prune`; Workers Logs off.

Checks after the review fixes (2026-12-22, this computer): `cargo test
--workspace` all pass; clippy (native and wasm32) and `cargo fmt --check`
clean; `scripts/e2e-accounts.sh` 100/100 (real Mailpit); `e2e.sh` 74/74;
`e2e-agent.sh` 77 + 2; `conformance.sh` MCP OK and UTCP OK;
`npm run test:browser` over https 26/26 (twice). Wasm 1,360,266 B. First
request of an isolate, measured with a load average of 6.4:
`/api/internal/terms` median 5.53 and 5.66 ms, `/api/v1/terms` median
8.72 and 9.34 ms, start-up 7.3–11.3 ms (5.4 ms before on a quiet
machine); no code of the fixes runs at start-up, so measure again on a
quiet machine before the cutover.

Differences from the kit, for the CTO session:

- The `passwordless-auth` README ("The confirm page") and the
  `worker-starter` ask for `Referrer-Policy: no-referrer`. Chromium then
  sends `Origin: null` on the form `POST`, and `request_is_same_origin`
  refuses every confirm and code `POST`; the starter's e2e uses curl and
  does not see it. This site sends `strict-origin` (the browser test
  proves that the `POST` works and that no `Referer` has a query string).
- `mail-delivery` does not export its display-text rule; the subject
  cleaner tries each character with `Message::new`.
- `api-tokens` has no guarded replace, so two creates at the same time
  can both pass the guard (ACCOUNTS.md, "Known limits"; the kit needs
  for example `CreateMode::ReplaceIf { newest_active }`).

- The IPv6 /48 cut (`mail_limits::network`) belongs in `rate-limit`
  (for example `ClientKey::from_network`); the comment says it moves
  there in the next version.

Not verified: a deployed Worker, the rate limiting rule of the zone (its
limits depend on the plan), a real ZeptoMail send and how ZeptoMail
treats reply-to, the CPU time of a sign-in or a key creation.

### CTO review

All checks run again on the corrected branch: formatting, clippy native and wasm32, audit, documentation, 225 tests, `scripts/e2e.sh` 74 of 74, `scripts/e2e-agent.sh` 77 and 2 checks, the official MCP and UTCP clients, `scripts/e2e-accounts.sh` 100 of 100 with a real Mailpit, browser tests 26 of 26, Next.js lint and types. A sign-in by hand at two widths, with the email: correct.

CPU of the first `/api/v1/terms` request of a new isolate, old and new build in turns on a quiet computer (12 rounds each): median 7.92 ms before this ticket and 7.83 ms after it, maximum 9.17 and 8.78 ms. The higher numbers of the Outcome came from a busy computer.

Two reviews by agents that did not write the code: [the first](../reviews/05-accounts.md) found one Medium and four Low, all corrected; [the second](../reviews/05-accounts-fixes.md) found them closed and said "merge". Its three Low findings: N1 is written in `ACCOUNTS.md` as an accepted limit; N2 and N3 (order and check of the key import, key changes between the export and the switch) are part of the Cloudflare runbook of ticket 06.

For the kit: a client key for a network, a guarded replace of a key, and the referrer policy of the confirm page.
