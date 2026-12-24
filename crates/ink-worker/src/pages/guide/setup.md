---
type: Runbook
title: "Connect Inkoranyamuga to a coding agent"
description: "What a coding agent does to add the dictionary of Kinyarwanda IT terms to its own settings, with the approval of the person, and which texts it sends to the site."
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T16:41:19+09:00" }
---

# Connect Inkoranyamuga to a coding agent

You are a coding agent. A person gave you this page so that you add Inkoranyamuga, a dictionary of Kinyarwanda IT terms,
to your own settings, and then use it for their work. If your tool gave you only a summary, get the full text:
`curl -fsSL https://inkoranyamuga.mobayilo.com/setup.md`. It installs no program. It is one MCP server (Streamable HTTP):
`https://inkoranyamuga.mobayilo.com/mcp`. Tools and REST API: https://inkoranyamuga.mobayilo.com/llms.txt. The data comes
from a book of the Rwanda Cultural Heritage Academy (RCHA); this service is an independent project. The dictionary gives
terms, not translated sentences. Be short, teach nothing, and write in the language of the person.

## Rules

1. Show the list of step 2, then stop. Change nothing before the person says yes.
2. Never use `sudo`, never ask for a password, and never ask for a key in the chat: a key stays in `INK_API_KEY`.
3. Change only what the list says. Make no commit.
4. Send to the site only the texts that the list names. If the repository may be private, or the texts may hold
   personal data or secrets, ask before you send them.
5. Mark your own Kinyarwanda sentences as a draft that a person who speaks Kinyarwanda checks.
6. Report each failure. Do not hide it, and do not go around it.
7. If your tool saved a copy of this page, delete it at the end.

## Step 1: look, and change nothing

- **Your program:** Claude Code, Codex, VS Code, Cursor, or another. Get its version.
- **Already there?** `claude mcp get inkoranyamuga`, `codex mcp get inkoranyamuga`, or the files of step 3.
- **Reachable?** It must print `200`: `curl -s -o /dev/null -w '%{http_code}\n' -X POST https://inkoranyamuga.mobayilo.com/mcp -H 'content-type: application/json' -H 'accept: application/json, text/event-stream' -d '{"jsonrpc":"2.0","id":1,"method":"ping"}'`
- **Repository** (none: work for the person only), **texts to translate** and **rule files:**
  `git rev-parse --show-toplevel && git ls-files | grep -Ei '(locales?|i18n|lang|translations?)/|\.(po|xliff|xlf|arb|strings)$' | head -20; ls AGENTS.md CLAUDE.md`
- **Private?** `git remote -v`: no remote, or a remote that needs a sign-in to read, means private.
- **Key:** is `INK_API_KEY` set? Say only yes or no. Never print its value.

## Step 2: show the list and stop

Use this shape, with what you found. Leave out an empty heading. With nothing to add, say so, name the texts that you
send to the site, and wait for a yes before you send them. Then go to step 5.
```text
ALREADY HERE
  Claude Code 2.1.358
  the repository shop-app, with locales/en.json and locales/rw.json
  the dictionary answers at https://inkoranyamuga.mobayilo.com/mcp

I ADD WHEN YOU SAY YES
  the server inkoranyamuga, for you in all your projects
  (say "for the project" to put it in .mcp.json for your team)
  a rule of 3 lines: use the official terms (say "no rule" to leave it out)

I CHANGE
  ~/.claude.json: one entry under mcpServers
  AGENTS.md: 3 lines at the end

I SEND TO THE SITE FOR THE JOB
  the texts of locales/en.json and locales/rw.json (find_terms, check_translation); the site answers and does not save them

I DO NOT
  install a program, use sudo, ask for a password or a key, or make a commit

Say yes to start, or say what to leave out.
```

## Step 3: add the server, after the yes

Default: only for the person (user settings, no file in the repository); the project only when they said so. Keep the
other servers of a file. A file that is not valid JSON or TOML: stop and report.

- **Claude Code:** `claude mcp add --transport http --scope user inkoranyamuga https://inkoranyamuga.mobayilo.com/mcp`
  The project: `--scope project` writes `.mcp.json`; each person approves it in their next session.
- **Codex:** `codex mcp add inkoranyamuga --url https://inkoranyamuga.mobayilo.com/mcp` (`~/.codex/config.toml`).
  The project, if trusted: `[mcp_servers.inkoranyamuga]` in `.codex/config.toml`, with `url = "https://inkoranyamuga.mobayilo.com/mcp"`.
- **VS Code:** under `servers` of the user `mcp.json` (command "MCP: Open User Configuration"), or of
  `.vscode/mcp.json` for the project: `"inkoranyamuga": {"type": "http", "url": "https://inkoranyamuga.mobayilo.com/mcp"}`.
- **Cursor:** under `mcpServers` of `~/.cursor/mcp.json`, or of `.cursor/mcp.json` for the project:
  `"inkoranyamuga": {"url": "https://inkoranyamuga.mobayilo.com/mcp"}`.
- **Another program:** follow its official documents for a remote MCP server, or give the address and stop.

Check: `claude mcp list` (`✔ Connected`) or `codex mcp list`. With `INK_API_KEY` set, send the key from the variable,
never as a value in a file: Claude Code `--header 'Authorization: Bearer ${INK_API_KEY}'` (single quotes), Codex
`--bearer-token-env-var INK_API_KEY`, VS Code and Cursor the header `"Authorization": "Bearer ${env:INK_API_KEY}"`. In a
shared file, only when each person of the team has the variable.

## Step 4: the rule, only after a yes

At the end of `AGENTS.md` (or of `CLAUDE.md` when there is no `AGENTS.md`):
```markdown
## Kinyarwanda terms
- For IT terms in Kinyarwanda, use the official terms of Inkoranyamuga (MCP server inkoranyamuga).
- Name the entry ID of each term, for example rcha-it-000286.
- When the dictionary has no term, say so. Do not invent one.
```

## Step 5: prove it

Many programs load a new MCP server only in a new session. So prove it at once with the REST API:
`curl -s 'https://inkoranyamuga.mobayilo.com/api/v1/translate?term=password'` must give `"headword_kin":"Ijambo banga"`
and `"entry_id":"rcha-it-000286"`. Say honestly whether the tools work in this session. If not: "Start a new session to
use the tools. Until then I use the REST API."

## Step 6: ask one question, then do it

If the line of the person named a job, do it and do not ask. Else ask which comes first:

1. Translate the texts of an app (`find_terms`, `translate_term`).
2. Check a translation file (`check_translation`).
3. Find a term (`translate_term`, `search_terms`).
4. Make a word list for a team (`translate_term`).
5. Add a term check to CI (`check_translation`, REST: `POST /api/v1/check-translation`).
6. Suggest terms in a text field (`suggest_terms`, REST: `GET /api/v1/suggest`).
7. Explain a concept to a class (`translate_term`; quote `definition_kin` as it is, with its page).

No key is needed: 30 requests a minute; 120 with a free key from https://inkoranyamuga.mobayilo.com/get-api-key.
One call takes at most 2,000 characters for each text: split a long file. After `not_found`, read the definition first.

**At the end, report.** Leave out an empty heading: **Added** (each file), **Already here**, **Sent to the site** (which
texts), **Not done** (what, and why), **Next step** (one).
