---
type: Spec
title: PRD — Inkoranyamuga Online Dictionary
description: Product requirements for the searchable Kinyarwanda IT terminology dictionary and its REST API.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-24T16:10:51+09:00" }
---

# PRD.md — Inkoranyamuga Online Dictionary
*Product Requirements Document*
*Last updated: 2026-12-23 (every entry of the book, ticket 18)*

---

## 1. Product Vision

**Inkoranyamuga** is the online, searchable version of Rwanda Cultural Heritage Academy's *Inkoranyamuga y'ikoranabuhanga* (2026) — the official Kinyarwanda IT terminology dictionary. It gives Rwandan tech professionals, students, and developers instant access to authoritative Kinyarwanda IT terms via a clean search interface and a public REST API.

> "Find the official Kinyarwanda IT term — instantly."

---

## 2. Target Users

| Persona | Who | Key Need |
|---|---|---|
| **Tech professional** | Rwandan software engineer or IT manager | Look up the canonical Kinyarwanda term for an English/French concept |
| **Student** | Rwandan tech student | Study Kinyarwanda IT vocabulary alongside familiar English/French concepts |
| **Developer** | Building a local application | Programmatically query canonical terms via API to label UI or generate specs |
| **Government analyst** | Writing technical requirements in Kinyarwanda | Authoritative reference for official terminology |

---

## 3. Problem Statement

Rwanda's official IT terminology dictionary exists only as a PDF. There is no way to search it, link to a specific entry, or query it programmatically. Tech professionals copy-paste from a PDF; developers have no way to look up canonical terms at build time; government writers have no searchable reference.

---

## 4. Solution

A publicly accessible trilingual search interface backed by a REST API and agent tools (MCP, A2A, UTCP, the agent card, `llms.txt`). Users type in any language and get the authoritative Kinyarwanda term, pronunciation, and definition. Developers call the API at build time to embed correct terminology. A contact form lets community members send corrections to the maintainers of this site.

---

## 5. User Stories

### Search & Discovery

1. As a tech professional, I want to type an English term (e.g. "database") and immediately see the canonical Kinyarwanda equivalent, so that I use the correct official term in my work.
2. As a student, I want to search in French (e.g. "base de données") and find the Kinyarwanda term, so that I study through familiar concepts.
3. As a Kinyarwanda speaker, I want to search for a partial Kinyarwanda headword and get results even with minor spelling variations, so that I can find terms without exact spelling.
4. As a user, I want results to appear as I type, so I don't have to press Enter.
5. As a user, I want to filter results by domain (e.g. "Computer Science"), so I can narrow results in a specific field.
6. As a user, I want to see how many results my search returns, so I can judge the breadth of matches.
7. As a user, I want to paginate through search results beyond the first page.
8. As a user, I want to click a result and see the full entry detail.
9. As a user, I want to browse all entries without a search query.
10. As a mobile user, I want the search to work well on a small screen.

### Entry Detail

11. As a user, I want the Kinyarwanda headword displayed prominently, so the authoritative term is immediately clear.
12. As a user, I want to see the pronunciation of the Kinyarwanda headword.
13. As a user, I want to see the Kinyarwanda definition.
14. As a user, I want to see all English equivalents.
15. As a user, I want to see all French equivalents.
16. As a user, I want to see the domain an entry belongs to.
17. As a user, I want to see the source page from the original publication.
18. As a user, I want to see a Kinyarwanda synonym if one exists.
19. As a user, I want a shareable URL for a specific entry.

### REST API

20. As a developer, I want to query `GET /api/terms?q=database` and receive a ranked JSON list, so I can look up canonical terms programmatically.
21. As a developer, I want to fetch a single entry at `GET /api/terms/rcha-it-000001`.
22. As a developer, I want to filter by domain via `GET /api/terms?domain=...`.
23. As a developer, I want consistent, documented JSON fields I can rely on across versions.
24. As a developer, I want pagination support (`page`, `limit` params).
25. As a developer, I want to list all domains at `GET /api/domains`.

### Submission Form

26. As a community member, I want to submit a correction to an existing entry via a form.
27. As a researcher, I want to suggest a new IT term missing from the dictionary.
28. As a submitter, I want a confirmation message after submitting.

### Attribution & About

29. As a user, I want an `/about` page explaining the source of the data.
30. As a user, I want footer attribution on every page: *"Data published by Rwanda Cultural Heritage Academy (2026). Independent project, not affiliated with RCHA. Built by Mobayilo Academy."*
31. As a government user, I want a link to the original RCHA publication.

---

## 6. Functional Requirements

### Search
- Single search box on the homepage
- Searches `headword_kin`, `english_terms`, and `french_terms` simultaneously with trigram similarity (the rules of PostgreSQL `pg_trgm`, in Rust)
- `headword_kin` weighted highest in ranking
- An entry that has exactly the typed text as its headword, synonym, English term or French term comes first (case, extra spaces and the form of the apostrophe do not count); the other results follow by score. The old routes `/api/terms` and `/api/internal/terms` keep the order of the old app.
- Minimum similarity threshold to filter noise
- Domain dropdown filter (normalized domain names)
- Paginated results (default 20 per page)

### Entry Page
- Route: `/entry/[entry_id]` (e.g. `/entry/rcha-it-000001`)
- Server-side rendered
- Kinyarwanda-first layout (see `PLANNING.md`)

### REST API
- `GET /api/v1/terms` — search with `q`, `domain`, `letter`, `page`, `limit`
- `GET /api/v1/terms/{id}` — single entry by `entry_id`
- `GET /api/v1/domains` — list of domains
- `GET /api/v1/translate?term=` — entries with exactly this English or French term
- `POST /api/v1/find-terms` — the glossary terms of an English or French text (at most 2,000 characters, 50 terms)
- `POST /api/v1/check-translation` — for each term of a source text, whether its Kinyarwanda translation has the headword or a synonym (`used` or `not_found`; `not_found` is not "wrong")
- `GET /api/v1/suggest?prefix=` — at most 10 terms in the three languages for the beginning of a word (at least 2 characters)
- The same seven tools for agents through MCP, UTCP, the agent card and `llms.txt`
- A2A 1.0 at `/a2a`: other AI agents call the seven tools and get the answer at once, as a finished task; nothing is stored
- JSON responses. No key needed: 30 requests a minute and at most 20 results; with a free key, 120 and 100
- The older routes `/api/terms`, `/api/terms/[id]` and `/api/domains` stay and need a key

### Guide
- `/guide` starts from the job of a person who localises software into Kinyarwanda (ticket 20). Seven jobs, each at its own address (`/guide`, then `/guide/jobs/<name>`): translate the texts of an app, check a translation file, find a term, make a word list for a team, add a term check to CI, suggest terms in a text field, explain a concept to a class. Each job has one line to paste into a coding agent, what the agent does, sends and changes, and a real answer of the tools
- `/setup.md` is the text that the agent follows (`text/markdown`): it shows a list and changes nothing before a yes, says which texts go to the site (the site does not save them), and proves the connection with "password"
- "Do it yourself": numbered pages, in simple English: Start (`/guide/start`), Get an API key, Use the REST API, Connect your agent, Check a translation, Explain a concept, Suggest terms while a person types
- Each step: what to do, a box with "Copy", and "You see:" with the real answer, made by the code of the tools; a test runs every command against a local Worker
- Agent pages: sentences to give to the agent, then the tool call behind them
- Page 7: a web page with a list of suggestions that a reader can run, without a key; a key stays on the reader's own server
- One list in the code gives the menu, its numbers, "Back", "Next" and the sitemap

### Contact Form
- Fields: purpose, entry ID (optional), suggested term, submitter name, submitter email, message
- The Worker sends a formatted email through ZeptoMail
- The message is not stored; only keyed digests for the daily limits

---

## 7. Non-Functional Requirements

| Requirement | Target |
|---|---|
| Search response time | < 300ms for typical query |
| Mobile usability | Fully functional at 375px width |
| No sign-in for search | Search, pages and the API work without an account; a free key (sign-in by email) raises the limits |
| Accessibility | Semantic HTML, keyboard-navigable |
| Design | Notion.so aesthetic — white, typographic, no logos |

---

## 8. Out of Scope (V1)

| Feature | Future phase |
|---|---|
| Admin review queue for submissions | V2 |
| Kinyarwanda UI language | V2 |
| Edit workflow / versioning | V2 |
| Download / export of full dictionary | V2 |
| Rwanda-local hosting | If/when available commercially |

---

## 9. Data Notes

- 1,624 entries (ticket 18; 1,356 before), all with non-empty `definition_kin`
- 314 entries have a `synonym_kin`; the search finds a synonym like the headword
- The headword is the main term of the book; the term after `HI:` is the synonym
- 44 raw domain strings in source data → normalized to 19 domains at seed time
- One entry of the book has no Kinyarwanda term: `pipeline/short_list.json`
- All entries are `review_status: auto_parsed` — not manually verified; noted on `/about`
- Source: *Inkoranyamuga y'ikoranabuhanga*, RCHA, 2026
