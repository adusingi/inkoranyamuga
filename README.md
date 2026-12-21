---
type: Readme
title: Inkoranyamuga
description: Unofficial, searchable web edition and REST API of RCHA's Kinyarwanda IT terminology dictionary.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-21T12:49:43+09:00" }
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

Requirements: Node.js 22.13+, pnpm 11, Docker, Python 3 and `pdftotext` (Poppler).

```bash
pnpm install
cp .env.example .env.local

# Build the dictionary data from the RCHA PDF (see "Dictionary data" below)
PDF_PATH=/path/to/Inkoranyamuga_y_ikoranabuhanga.pdf ./pipeline/run.sh

docker compose up -d db   # PostgreSQL on localhost:5436
pnpm db:migrate
pnpm db:seed
pnpm dev                  # http://localhost:3100
```

For more commands, deployment and troubleshooting, read
[docs/RUNBOOK.md](docs/RUNBOOK.md).

## Dictionary data

RCHA holds all rights in the dictionary content. For this reason, the
repository does not contain the PDF or the extracted entries. To get them:

1. Download the PDF from the
   [RCHA website](https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf).
2. Run `pipeline/run.sh`. It writes `data/dictionary.json`, which git ignores.

See [pipeline/README.md](pipeline/README.md) for the details.

## Contributing

Issues and pull requests are welcome. Work on a feature branch from
`development`. Before you open a pull request, run `pnpm lint` and
`pnpm build`.

To report an error in a dictionary entry, use the
[contact form](https://inkoranyamuga.mobayilo.com/contact).

## Licence

The code is licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE).
The licence does not cover the dictionary content, which belongs to RCHA.
