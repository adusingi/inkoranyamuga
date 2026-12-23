---
type: Ticket
title: "10 — A correction in a few seconds"
description: A visitor suggests a correction from the page of an entry with one text field, and the contact form asks only for what is necessary.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["07"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T09:54:21+09:00" }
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
- [ ] Every layer of `forms` has an end-to-end test on the local D1, for both pages
- [ ] No page says "sent" when nothing was sent
- [ ] The page of an entry has the same cache rules and no measurable extra CPU time
