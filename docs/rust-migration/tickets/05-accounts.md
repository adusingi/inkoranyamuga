---
type: Ticket
title: "05 — Accounts, API keys and contact form"
description: Sign-in with the kit, self-service API keys, import of the old keys with their owners, and the contact form.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["03", "04"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T09:51:11+09:00" }
---

# 05 — Accounts, API keys and contact form

Part of [the map](../map.md).

## Scope

- Sign-in with `passwordless-auth`, `passwordless-email` and `mail-delivery`, as in the starter: 6-digit code and link. No WorkOS code or setting.
- The account is the email address, trimmed and in lowercase.
- `/get-api-key`: a signed-in user sees the keys of the address (first characters, dates), makes a key, which is shown once and not sent by email, and revokes a key. A new key replaces the active ones.
- `xtask import-keys` reads a private export of the old `api_keys` table and writes SQL for D1. It applies the same address rule, refuses a row without the `ink_live_` prefix or a 64-digit hash, keeps two active keys of one address, can run twice, and prints counts only. The export file is never in the repository.
- `last_used_at` is written at most once an hour for each key.
- Contact form with reply-to, checks and a send limit. Subjects and fields as today. Sender `noreply@mobayilo.com`.

## Done when

- [ ] An end-to-end script with Mailpit covers sign-in by code and by link, make, use, replace and revoke a key, sign-out and the contact form
- [ ] An imported key works on `/api/terms`; its owner signs in and sees it; another address does not see it
- [ ] A fresh agent reviewed the product part of sign-in and keys, and the fixes
