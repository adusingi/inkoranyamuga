---
type: Ticket
title: "10 — A correction in a few seconds"
description: A visitor suggests a correction from the page of an entry with one text field, and the contact form asks only for what is necessary.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["07"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T11:50:28+09:00" }
---

# 10 — A correction in a few seconds

Part of [the map](../map.md).

## Why

Request of the owner (2026-12-23): the contact form gives work to the visitor. It asks for an
Entry ID, a term, a name, an email address and a message of at least 10 characters. To suggest a
correction must be very fast.

## What the visitor does

1. On the page of an entry, click "Suggest a correction".
2. The page `/entry/{id}/suggest` opens. It shows the entry (headword, English, French,
   definition), so nothing must be copied. The cursor is in the one field that is required:
   "What should change?".
3. Type, and click "Send".
4. The answer says "Thank you", with a link back to the entry.

One optional field: "Your email, only if you want an answer". No name, no Entry ID, no term.

## Decisions

- **A page of its own, not a form inside the entry page.** The entry page stays the same for every
  visitor and stays cacheable. The form needs a new signed stamp each time (`Cache-Control:
  no-store`). It works without JavaScript.
- **The entry comes from the path**, and the server reads its values from the dictionary. An unknown
  id is the 404 page of today. No hidden entry id.
- **The spam protection is the kit crate `forms` (v0.4.0)**: same origin, trap field, stamp, link
  limit, daily limits in D1. It replaces `src/account/contact_limit.rs`. The minute limit
  `RATE_LIMIT_CONTACT` stays, before the body is read. No Turnstile.
- **One form definition for both pages** (`/contact` and `/entry/{id}/suggest`), so the daily limits
  are shared. Limits a day: 30 for a client, 60 for a network, 200 for the site. A person who
  corrects many entries must not stop at 10.
- **`/contact` asks for less too:** message (required) and email (optional, "only if you want an
  answer"). The key rotation form (`?mode=api-key-rotation`) keeps its address and its text; its
  email stays required, and its name field goes.
- **The shortest message has 2 characters.** "typo" is a useful suggestion.
- **The email to the maintainers** has all facts, so the visitor does not give them: the suggestion
  first, then the current values and the link of the entry. Subject: "[Inkoranyamuga] Correction:
  {headword} ({entry id})". Without an email address of the visitor there is no reply-to, and the
  text says "The visitor left no email address".

## Done when

- [ ] From an entry page, a correction needs two clicks and one text, with a keyboard, with a screen
      reader and without JavaScript
- [ ] A refused form keeps the typed text, moves the focus to the problem, and says what to do
- [x] Every layer of `forms` has an end-to-end test on the local D1, for both pages
- [x] No page says "sent" when nothing was sent
- [x] The page of an entry has the same cache rules and no measurable extra CPU time

## Outcome

**Live since 2026-12-23, 11:48 (Asia/Tokyo)**, version `409d52d2`. The owner tested it on the
preview first and said yes to the live site. The two boxes that are not ticked are explained below
("Not ticked"); the owner accepted the page as it is.

Results of the CTO review, on the live site: 49 smoke checks pass; from the first click to "Thank
you" took 4.3 s with one real message; the entry, both fields and Send fit on a phone screen
without a scroll; a send that is too fast keeps the text; no console error. Tests after the merge
with `development`: 237 workspace tests, 145 account checks, 47 browser tests. The browser tests
now wait for the new page, because GitHub failed on a slow computer; a server that is slow on
purpose proves it (the old tests fail in 4 places there, the new ones in none).

The rest of this section is the report of the worker, branch `feat/easy-suggestion`.

- **Built.** Kit v0.4.0 with `forms`; migration `0006` (`forms::sql::SCHEMA`,
  `tests/schema.rs` keeps them equal); one form for `/contact` and
  `/entry/{id}/suggest` (`account::message`), its email
  (`account::message_mail`), its handler (`account_glue/message.rs`) and
  its pages (`pages/message_view.rs`, `suggest.html`). The entry page has one
  link, "Suggest a correction", below its facts. `contact_limit` and the old
  contact code are removed; the cron still prunes `contact_sends`. Docs:
  `crates/ink-worker/ACCOUNTS.md` ("Message forms"), `PAGES.md` ("Correction of
  an entry"), `docs/RUNBOOK-ACCOUNTS.md`, `docs/RUNBOOK-CLOUDFLARE.md`.
- **Checks.** fmt; clippy native and wasm32 with `-D warnings`; 258 workspace
  tests; `cargo audit` (one allowed warning, `chrono` unmaintained, already on
  `development`); `cargo deny check`; `test:config` (17); `test:scripts`;
  `e2e.sh` (74); `e2e-agent.sh` (49); `accounts-browser.sh`
  (`e2e-accounts.sh` 161 checks, then 47 browser tests); dry-run of both
  environments (1,434.36 KiB, gzip 532.35 KiB).
- **Fastest path**, first click on the entry page to "Thank you": 3.27–3.35 s
  in Chromium; the stamp needs 3 s.
- **Entry page.** Same cache rules (`tests/entry_page.rs`). First request of an
  isolate 4.22–4.62 ms (median 4.33) against 4.09–4.81 ms (median 4.22) before;
  warm 0.39 ms median both (`ACCOUNTS.md`, "Measurements").
- **Not ticked.** "With a screen reader": the labels, roles, focus and the
  keyboard path are tested in Chromium, but no real screen reader was used.
  "A refused form keeps the typed text": every refusal of `Form::receive` and
  after it keeps the text, moves the focus and says what to do, but three
  answers come before the body is read (by the decision "before the body is
  read" and the `forms` order): the minute limit (429 page "Go back, wait one
  minute, then send it again"), and a cross-site or too large request
  (403/413, an empty form that says to write the message on this page).
- **Deviation.** The email gives the entry id and link before the suggestion
  (the brief of the CTO, note 9), not after it.

