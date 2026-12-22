---
type: Report
title: "Comparison of the legacy routes: inkoranyamuga.mobayilo.com and inkoranyamuga-preview.<account>.workers.dev"
description: Every legacy route of inkoranyamuga.mobayilo.com (old) and inkoranyamuga-preview.<account>.workers.dev (new): status, content type and body of 459 of 459 planned requests; 0 real differences.
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T23:10:43+09:00" }
---

# Comparison of the legacy routes: inkoranyamuga.mobayilo.com and inkoranyamuga-preview.<account>.workers.dev

Run: complete. Requests compared: 459 of 459.

| Result | Count |
| --- | --- |
| Equal | 411 |
| Accepted difference | 48 |
| **Real difference** | **0** |

## Real differences

None.

## Accepted differences

- **A1** (order inside a group of equal headword and score): 43: `/api/terms?page=1&limit=100`, `/api/terms?page=2&limit=100`, `/api/terms?page=4&limit=100`, `/api/terms?page=5&limit=100`, `/api/terms?page=8&limit=100`, `/api/terms?page=9&limit=100`, `/api/terms?page=10&limit=100`, `/api/terms?page=11&limit=100`, `/api/terms?page=13&limit=100`, `/api/terms?page=14&limit=100`, `/api/terms?q=Access+to+data`, `/api/terms?q=Akugara`, …
- **A2** (page or limit that is not a number gives the default; the old site answers 500): 5: `/api/terms?page=abc`, `/api/terms?page=`, `/api/terms?limit=`, `/api/terms?limit=abc`, `/api/terms?q=computer&page=abc`
- **A3** (429: Retry-After header, and a different request count before it): 0

## 429 (`--with-429`)

- Old: 429 after 31 requests; new: after 40.
- Bodies: different (429 / 200: $: fields ['error', 'message', 'retry_after'] / ['data']). Retry-After: old none, new none (A3).

**Checked again by hand, because the script opens a new connection for each request.**
On one connection, the old site answers 429 at request 31 and the new site at request 32,
and the two bodies are equal. The new site also sends `Retry-After: 60`. On separate
connections, 45 requests in a row to the new site had no 429. The limits of Cloudflare are
approximate: each running copy of the Worker counts for itself and shares its count in the
background ([documentation](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/)).
A visitor can thus make more than 30 requests in a minute; a flood on one connection is stopped.

## Response times

Median / 90th percentile / maximum, in ms, measured by this script.

| Kind | Old | New |
| --- | --- | --- |
| 401 | 310 / 453 / 453 | 229 / 357 / 357 |
| 404 | 288 / 304 / 304 | 243 / 259 / 259 |
| domain | 349 / 624 / 627 | 262 / 366 / 418 |
| domains | 546 / 546 / 546 | 240 / 240 / 240 |
| entries | 568 / 732 / 877 | 370 / 469 / 495 |
| entry | 283 / 355 / 3618 | 267 / 403 / 3695 |
| letter | 312 / 460 / 849 | 246 / 323 / 338 |
| search | 345 / 438 / 1736 | 243 / 328 / 604 |
| all | 337 / 462 / 3618 | 247 / 342 / 3695 |
