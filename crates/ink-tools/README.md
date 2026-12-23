---
type: Readme
title: ink-tools
description: The four agent tools of Inkoranyamuga (search_terms, get_term, list_domains, translate_term), defined once on the kit crate agent-surface, with the limits per caller and the drift check of every interface.
---

# ink-tools

Maintained by adusingi. AI tools wrote much of the code.

The agent tools of the glossary, defined once with the kit crate
`agent-surface` (mobayilo-backend-kit 0.3.1). REST under `/api/v1`,
OpenAPI 3.1, MCP, the UTCP manual, the A2A agent card and `llms.txt` are
generated from `REGISTRY`; this crate has no copy of registry or MCP code
and no Workers runtime. `crates/ink-worker` serves it.

| Tool | REST | What it does |
| --- | --- | --- |
| `search_terms` | `GET /api/v1/terms?q&domain&letter&page&limit` | Similarity search over the Kinyarwanda headword and the English and French terms. The entries with exactly `q` as a term come first, then the others by score; `score` stays the similarity. Without `q`, a list in headword order. |
| `get_term` | `GET /api/v1/terms/{id}` | One entry by its `entry_id`. |
| `list_domains` | `GET /api/v1/domains` | The domains, by name (names in Kinyarwanda). |
| `translate_term` | `GET /api/v1/translate?term` | Every entry with exactly this English or French term; an empty `matches` with a `note` that names `search_terms` when none has it. |

## Limits per caller

The host gives each request a `Glossary` with the dictionary and the
`Limits` of the caller (map decision D6):

| Caller | Default page | Largest page |
| --- | --- | --- |
| `Limits::ANONYMOUS` (no key) | 20 | 20 |
| `Limits::KEY` (active key) | 20 | 100 |

A larger `limit` is reduced to the largest page; the answer gives the
`limit` that was used and the `max_limit` of the caller. The rate limits
are the host's (`ink_worker::caller`).

## Texts for agents

The service instructions and the tool descriptions are written for an
agent that does not know Kinyarwanda: what the glossary holds, that the
definitions are in Kinyarwanda, when to call `translate_term` and when
`search_terms`, and that an empty result means that the glossary has no
such term. The source is named plainly: the book "Inkoranyamuga
y'ikoranabuhanga" (2026), published by the Rwanda Cultural Heritage
Academy (RCHA); the service is an independent project.

The texts write the limits as words (a `&'static str` cannot hold a
constant). `crates/ink-worker/tests/limit_texts.rs` fails when they, or
the schema maximum of `limit`, differ from the levels of
`ink_worker::caller` and from `Limits`. The default and the largest page
come from `ink_core::DEFAULT_LIMIT` and `ink_core::MAX_LIMIT`.

## Tests

```bash
cargo test -p ink-tools
```

- `tests/drift.rs`: `agent_surface::testkit::check` (the same tools and
  schemas in every view, valid examples, the `llms.txt` lines through the
  router), the four names in each view, and the texts.
- `tests/tools.rs`: each tool on the committed dictionary, the limits, the
  refused inputs, and a dictionary that did not load (500).
