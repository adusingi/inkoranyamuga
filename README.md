---
type: Readme
title: Inkoranyamuga
description: Unofficial, searchable web edition, REST API and agent tools for RCHA's Kinyarwanda IT terminology dictionary, as a Rust Worker on Cloudflare.
---

# Inkoranyamuga

Maintained by adusingi. AI tools wrote much of the code.

Inkoranyamuga is a search website, a REST API and a set of agent tools for
the Kinyarwanda IT terminology dictionary *Inkoranyamuga y'ikoranabuhanga*
(2026). The [Rwanda Cultural Heritage Academy (RCHA)](https://www.rwandaheritage.gov.rw/)
published this dictionary as a PDF. This project makes its 1,624 complete
entries easy to search in Kinyarwanda, English and French.

Live site: <https://inkoranyamuga.mobayilo.com>

> **Independent project.** Inkoranyamuga is not affiliated with, or endorsed
> by, RCHA. For the official text, read the
> [RCHA publication](https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf).

## What it does

- Similarity search over the Kinyarwanda headwords and synonyms and the
  English and French terms, A–Z browsing and a filter by domain.
- A page for each entry, for example `/entry/rcha-it-000001`.
- A guide (`/guide`) for people who localise software into Kinyarwanda:
  seven jobs, each with one line for a coding agent (which follows
  `/setup.md`) and a real answer; and, to do it yourself, simple pages from
  the first search to an agent that checks a translation, with a command
  to copy and the real answer at each step.
- A REST API, an MCP server, an A2A endpoint with its agent card, a UTCP
  manual and `llms.txt`, all made from one definition of seven tools.
- Free API keys: sign in with your email address (a 6-digit code or a
  link), then make a key on `/get-api-key`.
- "Suggest a correction" on each entry page, a contact form, and three
  text sizes.

It is one Cloudflare Worker in Rust. The dictionary is in Cloudflare D1.

## Use the API

Start with the guide at <https://inkoranyamuga.mobayilo.com/guide>. The
reference is at <https://inkoranyamuga.mobayilo.com/api-docs>.
Without a key you get 30 requests a minute and at most 20 results; with a
key, 120 requests and 100 results.

```bash
curl 'https://inkoranyamuga.mobayilo.com/api/v1/terms?q=computer&limit=5'
curl 'https://inkoranyamuga.mobayilo.com/api/v1/terms/rcha-it-000001'
curl 'https://inkoranyamuga.mobayilo.com/api/v1/translate?term=database'
curl 'https://inkoranyamuga.mobayilo.com/api/v1/domains'

# With a key
curl -H 'Authorization: Bearer ink_live_…' 'https://inkoranyamuga.mobayilo.com/api/v1/terms?q=network'
```

The OpenAPI description is at `/api/v1/openapi.json`. The older routes
`/api/terms`, `/api/terms/{id}` and `/api/domains` stay for existing
clients; they need a key.

## Use it from an agent

| Interface | Address |
| --- | --- |
| MCP (Streamable HTTP) | `https://inkoranyamuga.mobayilo.com/mcp` |
| A2A 1.0 (JSON-RPC) | `https://inkoranyamuga.mobayilo.com/a2a` |
| UTCP manual | `https://inkoranyamuga.mobayilo.com/utcp` |
| A2A agent card | `https://inkoranyamuga.mobayilo.com/.well-known/agent-card.json` |
| Text for language models | `https://inkoranyamuga.mobayilo.com/llms.txt` |

The tools are `search_terms`, `get_term`, `list_domains`,
`translate_term`, and three tools for agents that work on a text:
`find_terms` (the glossary terms of an English or French text),
`check_translation` (the terms of a Kinyarwanda translation) and
`suggest_terms` (suggestions while a person types)
([crates/ink-tools](crates/ink-tools/README.md)).

A2A (Agent2Agent) is an open protocol that lets one AI agent ask another
agent to do a task and get the result. At `/a2a`, a message names a tool
and its input in one data part, and the answer is a finished task with
the same JSON as REST and MCP. Nothing is stored. The page
[/api-docs/reference/agents](https://inkoranyamuga.mobayilo.com/api-docs/reference/agents)
has a request to copy and its answer:

```bash
curl https://inkoranyamuga.mobayilo.com/a2a \
  -H 'Content-Type: application/json' -H 'A2A-Version: 1.0' \
  --data '{"jsonrpc":"2.0","id":1,"method":"SendMessage","params":{"message":{"messageId":"msg-1","role":"ROLE_USER","parts":[{"data":{"skill":"translate_term","input":{"term":"computer"}}}]}}}'
```

## Run it locally

You need:

- Rust through [rustup](https://rustup.rs). The file `rust-toolchain.toml`
  selects the version and the Wasm targets; rustup installs them at the
  first `cargo` command.
- `worker-build`: `cargo install worker-build@0.9.0 --locked`
- Node.js 22 or later, with npm.

No Cloudflare account is needed: Wrangler runs the Worker and a local D1
on your computer.

```bash
git clone https://github.com/adusingi/inkoranyamuga
cd inkoranyamuga/crates/ink-worker
npm ci                   # Wrangler, ESLint and Playwright, pinned
npm run migrate:local    # the tables in a local D1
npm run seed:local       # the dictionary into it (cargo xtask seed)
npm run dev              # builds the Worker and serves https://localhost:8791
```

Open <https://localhost:8791>. The certificate is self-signed, so the
browser shows a warning first. The search, the pages and the API work at
once. Sign-in and the contact form need mail settings in
`crates/ink-worker/.dev.vars` and a local [Mailpit](https://mailpit.axllent.org);
see [docs/RUNBOOK-ACCOUNTS.md](docs/RUNBOOK-ACCOUNTS.md).

## Test

From the root of the repository:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

From `crates/ink-worker` (they need `curl`, `python3` and `openssl`):

```bash
npm run lint                  # ESLint of the JavaScript
npm run test:config           # every environment has every binding
npm run test:scripts          # the deploy and measurement scripts
bash scripts/e2e.sh           # the Worker under wrangler dev, on a fresh local D1
bash scripts/e2e-agent.sh     # then: keys, limits and the agent surface
```

`bash scripts/accounts-browser.sh` tests sign-in, keys and contact with a
real Mailpit, then runs the browser tests. It needs Mailpit and, once,
`npx playwright install chromium`. CI runs all of these
(`.github/workflows/ci.yml`).

## Repository

| Folder | What it holds |
| --- | --- |
| `crates/ink-core` | The dictionary and its trigram search, without a platform |
| `crates/ink-tools` | The seven agent tools |
| `crates/ink-worker` | The Cloudflare Worker: routes, pages, accounts, D1 migrations, scripts |
| `xtask` | `cargo xtask seed`: the D1 seed SQL of the dictionary |
| `data` | `dictionary.json`, the entries |
| `pipeline` | The scripts that parsed the entries from the PDF |
| `docs` | The runbooks, the plan and the history of the work |

Deploy and operation: [docs/RUNBOOK.md](docs/RUNBOOK.md).

## Dictionary data

`data/dictionary.json` holds the entries. RCHA published them in the PDF
above. The scripts in [pipeline/](pipeline/README.md) parsed them from that
PDF; you need the scripts only to build the file again. The entries were
parsed by a program and nobody checked each one by hand. One entry of
the book has no Kinyarwanda term; it is listed in
`pipeline/short_list.json` and is not in the data.

To report an error, open the entry and click "Suggest a correction".

## Contributing

Issues and pull requests are welcome. Start a branch from `development`,
and run the tests above before you open a pull request.

## History

Until 2026-12-23 the site was a Next.js app with PostgreSQL, Drizzle,
WorkOS and Docker on Dokploy. The Rust Worker replaced it with the same
search results and API answers. The last code of that app is in git
under the tag `nextjs-final`; comments in the Rust code that name
TypeScript files (`src/lib/…`, `scripts/seed.ts`) mean the files at that
tag. The steps of the move are in [docs/rust-migration](docs/rust-migration/index.md).

## Licence

The code is licensed under the [Apache License 2.0](LICENSE). See
[NOTICE](NOTICE). The licence does not cover the dictionary content, which
RCHA published.
