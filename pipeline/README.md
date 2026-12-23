---
type: Readme
title: Dictionary data pipeline
description: Scripts that build data/dictionary.json from the RCHA PDF, and the checks of the definitions.
---

# Dictionary data pipeline

Maintained by adusingi. AI tools wrote much of the code.

These scripts read the RCHA publication *Inkoranyamuga y'ikoranabuhanga* (2026)
and write `data/dictionary.json`. The repository contains this file, so you
need the pipeline only to build it again. The repository does not contain the
PDF.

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

## How the parser works

| File | Responsibility |
| --- | --- |
| `book_text.py` | The pages without the title, the page number and the letter of the alphabet; the body of the book as one text |
| `page_rule.py` | The rule that found the 1,356 entries, one page at a time: all fields except the definition |
| `book_entries.py` | Where each entry of the book starts, also when the book has no full stop after a pronunciation |
| `definitions.py` | Each definition, from its `SH:` to the next label or the start of the next entry, across page ends |
| `parse_entries.py` | The command: Entry IDs, checks against the committed data, output files |
| `entry_files.py` | The JSON and CSV files |

Entry IDs are public addresses, so they never move. The parser reads the
committed `data/dictionary.json` and gives each entry the ID of the same entry
there. It stops with an error when an entry of that file is not found, when a
field other than `definition_kin` differs, or when it finds an entry without
an ID.

## Output

| File | Content |
| --- | --- |
| `data/dictionary.json` | The parsed entries (1,356). The seed script reads this file. |
| `pipeline/build/inkoranyamuga.txt` | The raw text from `pdftotext` |
| `pipeline/build/dictionary.csv` | The parsed entries as CSV |
| `pipeline/build/changed_definitions.json` | The definitions that differ from the committed data, with the kind of fault |
| `pipeline/build/lost_entries.json` | The entries of the book that the page rule does not find (269); they are not in the data |
| `pipeline/build/validation_report.json` | The QA summary (missing fields, duplicates) |

Git ignores the files in `pipeline/build/`.

## Checks

- `check_definitions.py` runs in CI without the book. No definition holds a
  label of the book or the headword and pronunciation of another entry. The
  definitions without a full stop at the end are the ones in
  `open_definitions.json`; each one was read in the book.
- `verify_book.py` needs the book text. Each definition follows an `SH:` in the
  book and ends at the next label or the next entry; every other field is equal
  to the old file:

  ```bash
  python3 pipeline/verify_book.py --input pipeline/build/inkoranyamuga.txt --old /path/to/old/dictionary.json
  ```

- The tests use a short invented text in the form of the book. CI runs them
  in `npm run test:scripts`; from the repository root:

  ```bash
  python3 -I -m unittest discover -s pipeline
  ```

## Notes

- The parser is conservative. Each entry gets `review_status: auto_parsed`.
- Some entries can contain parsing errors. Report them with the contact form
  on the website.
