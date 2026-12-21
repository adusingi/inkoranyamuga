---
type: Readme
title: Dictionary data pipeline
description: Scripts that build data/dictionary.json from a local copy of the RCHA PDF.
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-21T12:43:52+09:00" }
---

# Dictionary data pipeline

These scripts read the RCHA publication *Inkoranyamuga y'ikoranabuhanga* (2026)
and write `data/dictionary.json`, which the seed script loads into PostgreSQL.
The repository does not contain the PDF or its content, because RCHA holds all
rights in them.

## Requirements

- Python 3
- `pdftotext` from Poppler (`brew install poppler` or `apt install poppler-utils`)

## Run

1. Download the PDF from the
   [RCHA website](https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf).
2. From the repository root, run:

```bash
PDF_PATH=/path/to/Inkoranyamuga_y_ikoranabuhanga.pdf ./pipeline/run.sh
```

## Output

| File | Content |
| --- | --- |
| `data/dictionary.json` | The parsed entries (1,356). The seed script reads this file. |
| `pipeline/build/inkoranyamuga.txt` | The raw text from `pdftotext` |
| `pipeline/build/dictionary.csv` | The parsed entries as CSV |
| `pipeline/build/validation_report.json` | The QA summary (missing fields, duplicates) |

Git ignores all of these files.

## Notes

- The parser is conservative. Each entry gets `review_status: auto_parsed`.
- Some entries can contain parsing errors. Report them with the contact form
  on the website.
