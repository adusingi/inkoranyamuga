---
type: Ticket
title: "19 — The guide lets the agent do the work"
description: A prototype of the guide in which the reader pastes one line and the coding agent connects the dictionary, and a section with example use cases.
x-wayfinder-type: prototype
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["15", "18"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T14:16:28+09:00" }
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

- [ ] Three versions run on this computer, on phone and desktop
- [ ] `setup.md` connects Claude Code and Codex from nothing, and the answer to "password" is "Ijambo banga"
- [ ] Each use case has a request that a reader can paste, and an answer that the live tools gave
- [ ] The owner chose a version, and the choice is written here
