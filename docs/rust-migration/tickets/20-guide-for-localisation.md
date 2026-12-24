---
type: Ticket
title: "20 — The guide starts from the job, for people who localise software"
description: The guide opens with the jobs of people who localise software, gives one line for their coding agent for each job, and the site serves setup.md, the text that the agent follows.
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["19"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T17:33:32+09:00" }
---

# 20 — The guide starts from the job, for people who localise software

Ticket 19 has the question, the prototype and the choice of the owner (version B). The first readers are people who
localise software into Kinyarwanda, and people who look for a Kinyarwanda IT term.

## What to do

1. **`/guide` is version B.** The jobs, in this order: translate the texts of an app; check a translation file; find a
   term; make a word list for a team; add a term check to CI; suggest terms in a text field; explain a concept to a class.
   The page says "localisation" where a reader looks for it, and explains the word once.
2. **Each job has its own address**, with its own title and description, in the sitemap: the first job is `/guide`, the
   others are `/guide/jobs/<name>`. No query parameter.
3. **`/setup.md`** is the text for the agent, in `text/markdown`. Its list says, before the yes, which texts go to the
   site and that the site does not save them (only if the code proves it).
4. **The present pages stay** as "Do it yourself", with their addresses. The present page "Start" moves to
   `/guide/start`.
5. `llms.txt` names `/setup.md`.
6. The faults of the prototype: a title that opens a part shows that it opens; the steps of one list use one verb form.

## Not in this ticket

The long session of version C. A change of the home page. Messages to other sites.

## Done when

- [x] Seven jobs, each with its address, its line to paste, its steps and a recorded real answer
- [x] `setup.md` has tests: its addresses, its tools, its limits and its proof are those of the code
- [x] A real agent followed `setup.md` of the preview from the first line to the first result
- [x] Every old address of the guide still works
- [x] The pages are good at 390 and 1440 pixels, and work without JavaScript
- [x] All checks pass; preview; live after a yes of the owner (the checks pass; no preview, no release yet)

## Outcome

Branch `feat/guide-for-localisation` (worker, 2026-12-24). Not merged, not deployed.

**What is there**

- `guide::PAGES` (`src/pages/guide/list.rs`) is the one list, in two parts. Seven jobs: `/guide` (translate the texts
  of an app), `/guide/jobs/check-a-translation-file`, `/guide/jobs/find-a-term`, `/guide/jobs/make-a-word-list`,
  `/guide/jobs/check-terms-in-ci`, `/guide/jobs/suggest-terms-in-a-text-field`,
  `/guide/jobs/explain-a-concept-to-a-class`. Then "Do it yourself": Start moved to `/guide/start`; the other six
  addresses did not change. Menu, numbers, Back and Next stay inside a part. All fourteen are in the sitemap; each
  canonical address is the page itself. A job page has its own `<title>` ("Translate an app into Kinyarwanda", "Find
  a Kinyarwanda IT term", …) and description; the description of `/guide` has "localization" once.
- A job page keeps the look and the structure of version B. The lead explains localisation once (texts, dates,
  numbers, plurals; the dictionary gives the official IT terms). The jobs are links; below 40rem they are one closed
  fold ("Job" and the chosen job), so the chosen job is in view after a click on a phone (browser test). No left
  menu. "Your agent will" uses one verb form (a test); "It calls", "It sends to the site", "It changes"; the
  sentence "The dictionary gives terms, not translated sentences" on the jobs that write Kinyarwanda. The real
  answer is calls of the tools through MCP (`job_answers.rs`), recorded with the recorder of ticket 15. "Find a
  term" has a search form to `/?q=` (999px radius). The foot: the list of the agent (taken from `setup.md`) in a
  fold with a mark that turns, and "Do it yourself". The pages of "Do it yourself" have "Start from your job" above
  their menu. Nothing of A, C, the bar or `?variant=`.
- `/setup.md`: `text/markdown; charset=utf-8`, GET and HEAD, `public, max-age=3600` and CORS `*` (the rules of
  `llms.txt`), addresses of `PUBLIC_ORIGIN`, OKF front matter kept, 119 lines. `llms.txt` names it: one sentence in
  the instructions of `ink-tools` (our text; the kit did not change).

**What changed in `setup.md`, and why**

- The list has "I SEND TO THE SITE FOR THE JOB": the texts, for `find_terms` and `check_translation`; the site
  answers and does not save them. The test of ticket 19 showed that the agent had to say this itself.
- Rule 4: send only the texts of the list; ask first when the repository may be private (step 1 looks at
  `git remote -v`) or the texts may hold personal data or secrets.
- Rule 5: the agent marks its own Kinyarwanda sentences as a draft for a person who speaks Kinyarwanda.
- Step 6 lists the seven jobs of the page, in the same order, with their tools (a test).
- VS Code: the VS Code format (`servers` in the user `mcp.json` or `.vscode/mcp.json`, `${env:INK_API_KEY}`), not the
  Copilot CLI file of the prototype.
- The report has "Sent to the site". The text is shorter (two rules joined, wider lines) to stay under 120 lines.

**Nothing saves a request body** (checked in the code before the text was written): `wrangler.jsonc` has
`observability: { enabled: false }` at the top and in both environments; `kit_glue.rs` `surface` reads the body
into the request and logs only fixed texts (`console_error!` without data); `ink_tools::Glossary` holds only the
dictionary and the limits, and the tools only read the index; the only write on the path is the "last used" time
of a key (`caller::touch`, `D1Keys::used`), which holds no text; the crates `agent-surface` and `rate-limit` of the
kit (v0.6.0) print nothing.

**Clients, checked again on 2026-12-24**

| Client | Source | Result |
| --- | --- | --- |
| Claude Code | <https://code.claude.com/docs/en/mcp> | `--transport http`, `--scope user` or `--scope project`; run in an empty `HOME` and `CLAUDE_CONFIG_DIR`: a header in single quotes stays `${INK_API_KEY}` in the file and is sent with the value |
| Codex | <https://learn.chatgpt.com/docs/extend/mcp?surface=cli> | `codex mcp add … --url`, `[mcp_servers.<name>]`, project file for trusted projects; `--bearer-token-env-var` is in `codex mcp add --help` (0.177.4, run in an empty `HOME` and `CODEX_HOME`) |
| VS Code | <https://code.visualstudio.com/docs/agents/reference/mcp-configuration> | `servers` in the user `mcp.json` or `.vscode/mcp.json`, `type: http`, `${env:NAME}` |
| Cursor | <https://cursor.com/docs/mcp> | redirects to <https://docs.grok.com/build/agents-window/mcp> ("Grok Build"), which names `~/.cursor/mcp.json`, `.cursor/mcp.json`, `mcpServers`, `url`, `headers` and `${env:NAME}` |

**Tests.** `setup_tests.rs`: tools, limits (`MAX_LONG_TEXT`, the two rates), job list, proof on
`data/dictionary.json`, addresses, length, headers, `llms.txt`. `job_tests.rs`, `jobs.rs`, `job_answers.rs`: titles,
canonical addresses, line, rows, no left menu, the way back from "Do it yourself". `scripts/e2e_guide.py` (with
`e2e_guide_jobs.py` and `e2e_guide_compare.py`): the line of each job, each call of each real answer again on the
local Worker, the three `curl` commands of `/setup.md`, GET and HEAD, `llms.txt`; the Claude Code boxes now also set
`CLAUDE_CONFIG_DIR`. `smoke.sh`: `/setup.md` and one job page (64 checks, 23 requests).
`tests/browser/guide-jobs.test.mjs`: links, the phone fold, the marks, Copy, the search form, without JavaScript,
focus.

**Gate** (ports 8871, 9371, 18271, 11271): every line 0; 327 Rust tests, e2e 74, agent 101, A2A 25, guide 121,
smoke 64 twice, accounts 145, browser 95; OKF conformant. `build/index_bg.wasm` 1,994,524 B (689,303 gzip -9).

**Open:** a real agent on the preview (needs a deploy), the preview and the release.

### CTO review (2026-12-24)

Whole diff read and all checks run again. Three corrections: "Find a term" shows the search before the line for the
agent; "It changes in your project: nothing", because the agent changes its own settings; and `setup.md` names the
texts and waits for a yes also when the dictionary is connected already.

### Release (CTO, 2026-12-24)

Live since 17:31 (Asia/Tokyo), version `692f1aad`, commit `5f0fbf9`, with a yes of the owner. Smoke 64 of 64, the 14
guide pages open, the 8 guide programs work.

**A real agent (Claude Code 2.1.358)** followed `setup.md` of the preview from the first line to the first result, in
two steps, in example projects: it showed the list and stopped (two jobs); after "yes, for the project only" it wrote
`.mcp.json` and the rule, and checked the translation. On the live site only the first step was run. Codex: only its
commands. VS Code and Cursor: only their documents.

A test without the right to open web pages showed that an agent then answers from its own knowledge and suggests a form
that is not the official term. This is a limit of the agent's settings, not of the page.
