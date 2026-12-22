---
type: Ticket
title: "06 — CI, preview and comparison with production"
description: Continuous integration, a workers.dev preview, measurements on a deployed Worker, a real email test and a comparison with production.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["05", "09"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T13:30:09+09:00" }
---

# 06 — CI, preview and comparison with production

Part of [the map](../map.md).

## Scope

- CI: fmt, clippy, tests, audit, deny, `scripts/e2e.sh`, the browser tests (`npm run test:browser`), `wrangler deploy --dry-run`, Wasm size.
- A preview Worker on workers.dev with its own D1 and its own origin setting. The owner approves the deploy and sets the secrets.
- CPU time of each route on the deployed Worker, first and warm request.
- **Real ZeptoMail test:** a code email, a link-only email and a contact message arrive in a real inbox; the code and the link both sign in; a reply to the contact message goes to the sender. No cutover without this.
- A comparison script: all 1,356 entries, about 300 searches (ids, order, totals), each letter and domain, and the 200, 401, 404 and 429 answers of the legacy routes. The production key comes from an environment variable and is never printed. The script sends requests slowly.

## Done when

- [ ] The comparison report has no difference, or each difference is listed and accepted by the owner
- [ ] The CPU numbers are below 10 ms, or the owner accepted another plan
- [ ] The owner confirmed that the emails arrived
