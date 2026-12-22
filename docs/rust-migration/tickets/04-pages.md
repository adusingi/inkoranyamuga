---
type: Ticket
title: "04 — Web pages in Rust"
description: Server-rendered pages with the same look, nine themes and a small script.
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["02"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-22T09:51:11+09:00" }
---

# 04 — Web pages in Rust

Part of [the map](../map.md).

## Scope

- askama templates for `/`, `/entry/{id}`, `/about`, `/contact`, `/api-docs` and its reference pages, `/get-api-key`, the 404 and error pages. The forms work in ticket 05.
- Same look as today: nine themes, stored in `localStorage` under the same key, font sizes, Cormorant Garamond and Inconsolata served by the Worker itself.
- Search works without JavaScript. With JavaScript, results change while the user types, as today (pause of 250 ms). A newer answer is never replaced by an older one. The browser address follows the search, so a result can be shared.
- The API pages describe `/api/v1`, MCP and UTCP, and keep the legacy routes. The numbers come from the code, not from hand-written text.
- Security headers and a strict content security policy with no inline script except by nonce. Page titles, descriptions, `sitemap.xml` and `robots.txt`.

## Done when

- [ ] Screenshots of each page at 390, 768 and 1440 pixels, old and new side by side, in the default theme and one light theme; each visible difference is fixed or listed with its reason
- [ ] Keyboard use and contrast are checked
- [ ] Search with JavaScript off works
