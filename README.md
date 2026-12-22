---
type: Readme
title: Inkoranyamuga
description: Unofficial, searchable web edition and REST API of RCHA's Kinyarwanda IT terminology dictionary.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-22T09:58:55+09:00" }
---

# Inkoranyamuga

Inkoranyamuga is a search website and a REST API for the Kinyarwanda IT
terminology dictionary *Inkoranyamuga y'ikoranabuhanga* (2026). The
[Rwanda Cultural Heritage Academy (RCHA)](https://www.rwandaheritage.gov.rw/)
published this dictionary as a PDF. This project makes its 1,356 terms easy to
search in Kinyarwanda, English and French.

Live site: <https://inkoranyamuga.mobayilo.com>

> **Independent project.** Inkoranyamuga is not affiliated with, or endorsed
> by, RCHA. For the official text, read the
> [RCHA publication](https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf).

## Features

- Fuzzy search across Kinyarwanda headwords and English and French terms
  (PostgreSQL `pg_trgm`)
- A–Z browsing and filters by domain
- A shareable page for each entry (`/entry/rcha-it-000001`)
- A REST API with API keys and documentation at `/api-docs`
- A contact form for corrections, and several colour themes

## Stack

Next.js 16 (App Router) · React 19 · Tailwind CSS 4 · Drizzle ORM ·
PostgreSQL 16 with `pg_trgm` · WorkOS AuthKit (API key sign-in) ·
ZeptoMail (email) · Docker and Dokploy (deployment).

## Quick start

Requirements: Node.js 22.13+, pnpm 11 and Docker.

```bash
pnpm install
cp .env.example .env.local

docker compose up -d db   # PostgreSQL on localhost:5436
pnpm db:migrate
pnpm db:seed
pnpm dev                  # http://localhost:3100
```

For more commands, deployment and troubleshooting, read
[docs/RUNBOOK.md](docs/RUNBOOK.md).

## Dictionary data

`data/dictionary.json` holds the entries. They come from the PDF that RCHA
published (see the link above). The scripts in [pipeline/](pipeline/README.md)
parsed them from that PDF; you need the scripts only to build the file again.

## Contributing

Issues and pull requests are welcome. Work on a feature branch from
`development`. Before you open a pull request, run `pnpm lint` and
`pnpm build`.

To report an error in a dictionary entry, use the
[contact form](https://inkoranyamuga.mobayilo.com/contact).

## Licence

The code is licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE).
The licence does not cover the dictionary content, which RCHA published.
