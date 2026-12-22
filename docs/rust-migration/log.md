# Log

## 2026-12-23

- Each entry page shows its Entry ID with a copy button, and the contact form says where to find it (request of the owner). CTO review: all checks run again; tested on the preview, then live. CPU numbers from the switch to 01:53: 710 requests, none stopped.
- Ticket 07, steps 4 and 5: `inkoranyamuga.mobayilo.com` runs on the Rust Worker since 00:09 (Asia/Tokyo). All smoke checks pass, and the owner confirmed one sign-in, one key and one contact message. First CPU numbers: 540 requests, none stopped. Open: the old site goes away, then `main` is pushed; CPU numbers until 2026-12-30.

## 2026-12-22

- Ticket 07, step 3: daily limits for sign-in emails and contact messages with kit 0.3.1, tested on the preview. Decisions of the owner: no key import, no backup, no wait for the old site after the check of the new one. The D1 limit of the Free plan (10 databases) is reached, so production needs a free place.
- Ticket 06 resolved: the owner accepted the three known differences of the comparison. Next: ticket 07, the daily limits first, then the cutover.
- The preview answers 459 legacy requests like the live site: 0 real differences, three known ones. The first email test failed, because the kit refused a ZeptoMail token that ends with `=`; corrected in kit 0.3.1, and the owner then confirmed the emails.
- The preview is on Cloudflare (Workers Free plan) and passes the smoke test. The first request of an isolate uses 29 to 77 ms of CPU time, above the limit of 10 ms. Decision of the owner: stay on the Free plan, monitor after the release, and take the paid plan when more requests go above the limit.
- Ticket 06, part without Cloudflare: environments for the preview and production, preflight, smoke test, comparison script, CPU script, the check and the revokes of the key import, CI for the Worker, two runbooks. CTO review: all checks run again. The preview itself, the CPU numbers, the emails and the comparison are open.
- Decision: daily limits in the code replace the rate limiting rule in the Cloudflare zone, which the Free plan cannot express (ticket 07, step 3).
- Ticket 05 resolved: sign-in by email with a code or a link, the API key page, "Sign out everywhere", the contact form and the import tool for the old keys. Two security reviews by fresh agents; every finding is corrected, accepted in `ACCOUNTS.md`, or part of ticket 06. CTO review: all checks run again. The first `/api/v1` request is not slower.
- Ticket 03 resolved: the four tools through REST `/api/v1`, MCP, UTCP, an A2A card, OpenAPI and `llms.txt`, with limits for each caller; the API pages take their paths, parameters and examples from the registry. The kit comes from its tag `v0.2.0`. CTO review: all checks run again. The first `/api/v1` request uses a median of 7.80 ms and a maximum of 8.91 ms of CPU locally; the target of 6.5 ms is not reached, and ticket 06 decides with a deployed Worker.
- Ticket 04 resolved: the web pages in Rust with the same look, ten themes, search with and without JavaScript, and a strict content security policy. CTO review: all checks run again; a failed search and a page after the last one were fixed. A first page request uses up to 6.16 ms of CPU locally. Ticket 06 also puts the end-to-end and browser tests into CI.
- Ticket 09 resolved: the stored index is read in place. First request of a new isolate in the CTO review: median 4.67 ms and maximum 4.99 ms of CPU locally (before: up to 10.95 ms).
- Ticket 02 resolved: `ink-worker` answers the internal routes from D1, `cargo xtask seed` writes the data, `translate` treats quote forms as equal. CTO review: all checks run again. The first request of a new isolate used up to 10.95 ms of CPU locally, so ticket 09 is new.
- Ticket 01 resolved: Cargo workspace, `data/dictionary.json` committed, crate `ink-core` with the trigram search of PostgreSQL (603 golden cases with equal ids, order, scores and totals), `translate`, a benchmark and a Rust CI job. CTO review: all checks run again, golden files made again from PostgreSQL without a difference. Rows with an equal headword and score have a fixed order now (entry id); PostgreSQL gives them in no fixed order.
- Bundle created: map and tickets 01 to 08. The owner accepted the plan and the decisions N1 to N8.
