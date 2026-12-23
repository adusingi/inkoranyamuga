---
type: Readme
title: ink-tools
description: The seven agent tools of Inkoranyamuga (search_terms, get_term, list_domains, translate_term, find_terms, check_translation, suggest_terms), defined once on the kit crate agent-surface, with the limits per caller and the drift check of every interface, A2A included.
---

# ink-tools

Maintained by adusingi. AI tools wrote much of the code.

The agent tools of the glossary, defined once with the kit crate
`agent-surface` (mobayilo-backend-kit 0.6.0). REST under `/api/v1`,
OpenAPI 3.1, MCP, A2A 1.0 at `/a2a`, the UTCP manual, the A2A agent card
and `llms.txt` are generated from `REGISTRY`; this crate has no copy of
registry, MCP or A2A code and no Workers runtime. `crates/ink-worker`
serves it. Over A2A, each tool is a skill of the card: a message names it
and its input in one data part, and the answer is a finished task whose
artifact is the JSON of REST and MCP.

| Tool | REST | What it does |
| --- | --- | --- |
| `search_terms` | `GET /api/v1/terms?q&domain&letter&page&limit` | Similarity search over the Kinyarwanda headword and the English and French terms. The entries with exactly `q` as a term come first, then the others by score; `score` stays the similarity. Without `q`, a list in headword order. |
| `get_term` | `GET /api/v1/terms/{id}` | One entry by its `entry_id`. |
| `list_domains` | `GET /api/v1/domains` | The domains, by name (names in Kinyarwanda). |
| `translate_term` | `GET /api/v1/translate?term` | Every entry with exactly this English or French term; an empty `matches` with a `note` that names `search_terms` when none has it. |
| `find_terms` | `POST /api/v1/find-terms` `{text}` | Every English or French term in a text of at most 2,000 characters, in its order: whole words, the longest term first, a plural of the last word (`plural: true`), one result with a `count` for a term twice, and the entries. At most 50 terms; `total` and a `note` say when there are more. |
| `check_translation` | `POST /api/v1/check-translation` `{source, translation}` | For each term of `source`: the Kinyarwanda `headwords` (headword and synonyms) and `status` `used` or `not_found`, with the counts of both. A `note` says that `not_found` is not "wrong". |
| `suggest_terms` | `GET /api/v1/suggest?prefix&limit` | At most 10 suggestions in the three languages: the exact term, then terms that start with `prefix`, then terms with a later word that starts with it; shorter first. A prefix has at least 2 characters. |

The search of the last three is in `ink-core` (`find.rs`, `check.rs`,
`suggest.rs`); `src/text_tools.rs` checks the limits and names the field
and its limit in each error (`text is longer than 2000 characters`).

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
definitions are in Kinyarwanda, which tool does which job (translate or
explain a term: `translate_term`; the terms of a text: `find_terms`;
check a translation: `check_translation`; suggest while a person types:
`suggest_terms`; similar terms: `search_terms`), and that an empty result means that the glossary has no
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
  router), the seven names in each view, and the texts.
- `tests/tools.rs`: each tool on the committed dictionary, the limits, the
  refused inputs, and a dictionary that did not load (500).
- `tests/text_tools.rs`: the answers of the three tools for texts, each
  limit + 1 with the message that names the field, and more than 50
  terms.
