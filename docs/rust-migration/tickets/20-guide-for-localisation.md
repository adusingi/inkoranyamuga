---
type: Ticket
title: "20 — The guide starts from the job, for people who localise software"
description: The guide opens with the jobs of people who localise software, gives one line for their coding agent for each job, and the site serves setup.md, the text that the agent follows.
x-wayfinder-type: task
x-wayfinder-status: claimed
x-wayfinder-blocked-by: ["19"]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T15:49:34+09:00" }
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

- [ ] Seven jobs, each with its address, its line to paste, its steps and a recorded real answer
- [ ] `setup.md` has tests: its addresses, its tools, its limits and its proof are those of the code
- [ ] A real agent followed `setup.md` of the preview from the first line to the first result
- [ ] Every old address of the guide still works
- [ ] The pages are good at 390 and 1440 pixels, and work without JavaScript
- [ ] All checks pass; preview; live after a yes of the owner
