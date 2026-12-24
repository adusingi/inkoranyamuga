---
type: Readme
title: Dictionary data pipeline
description: Scripts that build data/dictionary.json from the RCHA PDF, and the checks of the entries and definitions.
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
| `book_entries.py` | Where each entry of the book starts, also when the book has no full stop after a pronunciation |
| `entry_fields.py` | The fields of one entry: headword, pronunciation, synonyms (`HI:`), English and French terms, domain |
| `definitions.py` | Each definition, from its `SH:` to the next label or the start of the next entry, across page ends |
| `parse_entries.py` | The command: Entry IDs, the short list, output files |
| `entry_files.py` | The JSON and CSV files |

One rule finds the entries: `book_entries.py`. The headword is the main term
of the book, the first name with its pronunciation. What follows `HI:` is the
synonym. When an entry has more than one synonym text (two `HI:` labels, or a
second name without `HI:`), they are joined with `; `. The text of every
field is the text of the book; no word is written, translated or corrected.
One rule changes the form of a headword: five headwords of the book have
dashes that fill the line (`Ururimi----nyubakankoranabuhanga----`). Their
pronunciation has a space for the dashes between the words and nothing at
the end, so the headword does too (`Ururimi nyubakankoranabuhanga`). Fill
dashes are two or more `-`, or a long dash `—` between two letters; a hyphen
inside a word stays.

Some entries of the book miss the label of a part. When the part is there,
the parser reads it by its place: English terms before `Fr:` without `Eng:`,
a domain name of the book at the end of the French terms without `NK:`, a
definition after the domain without `SH:`. An entry without a headword,
English terms, a domain or a definition is not complete: it goes on the
short list (`short_list.json`) with its reason, and not in the data.

Entry IDs are public addresses, so they never move. The parser reads the
committed `data/dictionary.json` (the registry). An entry of the registry is
the entry of the book with the same definition (for two equal definitions,
also the same English terms), and it keeps its ID when its headword changes.
A new entry gets the next free number, in the order of the book, so the file
is in ID order. The parser stops with an error when an entry of the registry
is not found.

## Output

| File | Content |
| --- | --- |
| `data/dictionary.json` | The parsed entries. The seed script reads this file. |
| `pipeline/short_list.json` | The number of entries of the book, and the entries that are not complete, with the reason |
| `pipeline/build/inkoranyamuga.txt` | The raw text from `pdftotext` |
| `pipeline/build/dictionary.csv` | The parsed entries as CSV |
| `pipeline/build/changed_entries.json` | The entries of the registry whose fields changed, with the old and new values |
| `pipeline/build/new_entries.json` | The entries that have a new ID |
| `pipeline/build/validation_report.json` | The QA summary (missing fields, duplicates) |

Git ignores the files in `pipeline/build/`.

## Checks

- `check_entries.py` runs in CI without the book. The number of entries is
  the number of entries of the book less the short list; the Entry IDs are
  `rcha-it-000001` to the last one, in file order; no field holds a label of
  the book; no headword is also an English or French term of its entry,
  except the known ones in `term_headwords.json`; no headword has fill
  dashes, and the five headwords that the book prints with them have the
  words of their pronunciation.
- `check_definitions.py` runs in CI without the book. No definition holds a
  label of the book or the headword and pronunciation of another entry. The
  definitions without a full stop at the end are the ones in
  `open_definitions.json`; each one was read in the book.
- `verify_book.py` needs the book text. The entries of the book are the
  entries of the data and of the short list. Each definition follows an
  `SH:` in the book (or the domain, when the book has no `SH:`) and ends at
  the next label or the next entry. Each entry of the old file has the same
  definition and page under its ID:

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
