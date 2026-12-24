---
type: Ticket
title: "19 — The guide lets the agent do the work"
description: A prototype of the guide in which the reader pastes one line and the coding agent connects the dictionary, and a section with example use cases.
x-wayfinder-type: prototype
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["15", "18"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T01:26:22+09:00" }
---

# 19 — The guide lets the agent do the work

The owner asked for this on 2026-12-24: most software engineers work with an agent, so the agent installs
everything. The model is https://ikarita.dev: "Read https://ikarita.dev/setup.md and follow it."

## The question

What does the guide look like when the first thing that a reader does is to paste one line into a coding agent?

## What ikarita does, and what we take

- One line to paste, at the top of the page, with a copy button.
- `setup.md` is written for the agent: rules, look and change nothing, show a list and stop, install after a
  yes, prove that it works, report. The reader can read all of it before the paste.
- The page says what the agent will do, shows an example of the list, and promises: nothing changes before a yes.
- "Or do it yourself" stays, below.

Inkoranyamuga installs no program. Its agent adds one address (`/mcp`) to the settings of the reader's agent, and
at the reader's wish a short rule in the project ("use the official terms"). So the proof is a real answer.

## What to do

1. A prototype on the throwaway branch `prototype/agent-guide`, never merged: three different versions of `/guide`,
   selected with `?variant=A|B|C`, each with a section of example use cases.
2. A first `setup.md`, served by the prototype, tried with real agent programs in empty settings folders.
3. The owner chooses. Then a second step on a feature branch writes the chosen version with tests.

## Done when

- [x] Three versions run on this computer, on phone and desktop
- [x] `setup.md` connects Claude Code and Codex from nothing, and the answer to "password" is "Ijambo banga"
- [x] Each use case has a request that a reader can paste, and an answer that the live tools gave
- [x] The owner chose a version, and the choice is written here

## Outcome

The owner chose **B, "Start from your job"** on 2026-12-24, for people who localise software and look for terms in
Kinyarwanda. The three versions were on the local branch `prototype/agent-guide` (commit `293dbb0`), which was never
merged and was deleted on 2026-12-25 (yes of the owner). Ticket 20 wrote B with tests.

**The test of `setup.md` with a real agent** (Claude Code 2.1.358, an example project with `locales/en.json` and
`locales/rw.json`):

1. It looked, showed the list and stopped. It changed nothing.
2. After "yes, for the project only" it wrote `.mcp.json` and three lines in `AGENTS.md`, proved "password" with
   the REST API, said that the tools need a new session, and checked the translation: "password" is used, "file"
   is not found ("dosiye"), and one text is missing.

Codex: only its commands were run (`codex mcp add`, `list`, `get`, `remove`) in an empty settings folder. VS Code
and Cursor: checked against their documents, not run.

**What the test found:** a check sends the texts of the reader to the site. `setup.md` did not say so; the agent
did. The list must say it before the yes.
