---
type: Ticket
title: "03 — Key check, REST /api/v1 and the agent surface"
description: The four tools in one registry, served as REST, OpenAPI, MCP, UTCP, A2A card and llms.txt, with limits per caller.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["02", "kit v0.2.0"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T09:51:11+09:00" }
---

# 03 — Key check, REST /api/v1 and the agent surface

Part of [the map](../map.md).

## Scope

- `crates/ink-tools`: `search_terms`, `get_term`, `list_domains`, `translate_term`, on the kit crate `agent-surface`. No copy of registry or MCP code.
- `GET /api/v1/terms`, `/api/v1/terms/{id}`, `/api/v1/domains`, `/api/v1/translate`; `/api/v1/openapi.json`, `/mcp`, `/utcp`, `/.well-known/agent-card.json`, `/llms.txt`.
- Limits with the kit crate `rate-limit` and Cloudflare bindings (namespace ids that no other Worker of the account uses; 1001 to 1005 are taken): anonymous 30 per minute per client and 20 results; key 120 per minute and 100 results; legacy routes 30 per minute per key; site pages 300 per minute per client, which is also the outer limit before a key lookup.
- Keys with the kit crate `api-tokens`. Legacy 401 and 429 answers keep their exact bodies.
- A `limit` above the maximum of the caller is reduced to the maximum, and the answer says which limit was used.

## Done when

- [ ] A drift test proves that every interface lists the same tools and schemas
- [ ] The official MCP SDK and python-utcp call all four tools against `wrangler dev`
- [ ] Tests for each limit, for a revoked key, an unknown key and a key of another application
