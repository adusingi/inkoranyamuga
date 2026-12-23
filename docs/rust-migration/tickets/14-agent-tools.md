---
type: Ticket
title: "14 — Tools for agents that translate, teach and write"
description: Three new tools on every agent interface (find the official terms in a text, check a translation, suggest terms while a person types), and a page that shows an agent how to do each job.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["12"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T16:28:44+09:00" }
---

# 14 — Tools for agents that translate, teach and write

Part of [the map](../map.md). The owner asked for it on 2026-12-23.

## Why

The owner named three jobs that an agent must be able to do with MCP and with the REST API:

1. A localisation agent checks a Kinyarwanda software translation against the official terms.
2. A teaching agent explains an IT concept with the official headword and its definition.
3. A writing tool suggests the official term while a person types.

Test on the live MCP server, 2026-12-23:

| Job | Today |
| --- | --- |
| 1 | `translate_term` and `search_terms` find nothing useful in "Enter your password to open the file" |
| 2 | Works: `translate_term` with "firewall" gives the headword, the definition and the page of the book |
| 3 | `search_terms` with "pass" gives "Iyemezamwirondoro" and "Paki", not "Ijambo banga" (password) |

## Decisions of the CTO

- **Three new tools in the one registry** (`ink-tools`), so REST, OpenAPI, MCP, UTCP, the agent card and
  `llms.txt` all get them. The search logic is in `ink-core`. The four old tools do not change.
- **`find_terms`**, `POST /api/v1/find-terms`: `text` (English or French) → every official term in it, in
  the order of the text: the words as they stand in the text, the matching term, its language, and the
  entries (an entry as `get_term` gives it).
  - Whole words only. The longest term wins ("default password", not "password"). Case, extra spaces and
    the form of the apostrophe do not count (the key of `translate`).
  - A simple plural of the last word also matches ("passwords", "files"). The answer says that it did.
  - The same term twice in the text is one result, with a count.
- **`check_translation`**, `POST /api/v1/check-translation`: `source` (English or French) and
  `translation` (Kinyarwanda) → for each official term of the source: the official headwords, and
  `status`: `used` when the translation has one of the headwords (or the synonym) as whole words, else
  `not_found`. Also the counts of both.
  - `not_found` is not "wrong". Kinyarwanda words change their form (plural, a joined vowel), and an
    English word can have another sense in the sentence. The description and a `note` say so, and ask the
    agent to look at the definition before it corrects a person. The tool never guesses a form.
- **`suggest_terms`**, `GET /api/v1/suggest?prefix=…&limit=…`: the beginning of a word in Kinyarwanda,
  English or French → at most 10 short suggestions (the term that matches, its language, the headword,
  the `entry_id`). Order: the exact term, then terms that start with the prefix, then terms with a later
  word that starts with it; shorter terms first. At least 2 characters.
- **Job 2 needs no new tool.** The new page and the service text show how to do it with `translate_term`.
- **Limits.** `text`, `source` and `translation`: at most 2,000 characters each; at most 50 terms in one
  answer, and the answer says when there are more. The request limits stay (30 a minute, 120 with a key).
  The page says that a writing tool waits until the person stops for 250 ms, and uses a key.
- **CPU.** The site stays on the Workers Free plan (10 ms). The longest allowed input must stay near the
  cost of a normal search. Measure it.
- **The page "AI agents"** (`/api-docs/agents`): the three jobs, each with one request to copy and the real
  answer, made by the code of the tools like the other examples. The REST pages get the three routes.
- The texts keep the rule: do not invent a Kinyarwanda term. The data is published by RCHA; this is an
  independent project.

## Not in this ticket

- **A2A messages.** The agent card is there, but an A2A client cannot send a message: the kit crate
  `agent-surface` does not have this interface yet. It is a request to the kit. When the kit has it, all
  tools get it at once.
- **The definitions that are cut at a page end** (about 60). They limit job 2 and get their own ticket.

## Done when

- [ ] The three jobs work through MCP and REST in the end-to-end tests, with the examples above
- [ ] `testkit::check` passes with seven tools; the official MCP SDK and python-utcp call the new tools
- [ ] Tests: longest term, whole words, plural, apostrophes, accents, a term twice, French, an empty text, the
      limits + 1, more than 50 terms, no term, a headword inside another word, the synonym
- [ ] Every one-word and many-word term of the dictionary is found by `find_terms` in a sentence, and is
      the first suggestion for its full text in `suggest_terms` (a test over the whole dictionary)
- [ ] CPU of the longest input, first and warm request, in the outcome
- [ ] The page and the REST pages have the new tools, and their examples are real answers
