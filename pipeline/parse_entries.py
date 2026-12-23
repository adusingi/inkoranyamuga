#!/usr/bin/env python3
"""Parse the text of the RCHA book into the entries of `data/dictionary.json`.

The page rule (`page_rule.py`) finds the entries and all their fields except
the definition. The definition comes from the body of the book, the cleaned
pages as one text (`definitions.py`). Entry IDs are public addresses: each
entry gets the ID of the same entry in the registry (the committed
`data/dictionary.json`), and the parser stops with an error when an entry of
the registry is not found, when a field other than the definition differs,
or when it finds an entry that has no ID.
"""

from __future__ import annotations

import argparse
import bisect
import json
import sys
from collections import deque
from pathlib import Path
from typing import Any

from book_entries import book_entries
from book_text import Body, clean_pages, join_pages, last_title_page
from definitions import fault, read_definition
from entry_files import FIELDS, write_csv, write_json
from page_rule import PageEntry, page_entries

Record = dict[str, Any]
Key = tuple[int, str, str, tuple[str, ...], str]


class ParseError(Exception):
    """The parse does not give the entries of the registry."""


def _key(page: int, headword: str, pron: str, english: list[str], domain: str) -> Key:
    return (page, headword, pron, tuple(english), domain)


def _registry_key(entry: Record) -> Key:
    return _key(
        entry["source_page"],
        entry["headword_kin"],
        entry["pronunciation_kin"],
        entry["english_terms"],
        entry["domain"],
    )


def find_body(pages: list[str], found: list[PageEntry], last_page: int) -> Body:
    """The pages from the first entry of the page rule to `last_page`, the
    last page with the title of the book: the introduction and the back cover
    stay out."""
    if not found:
        raise ParseError("the page rule finds no entry")
    return join_pages(pages, found[0].page, last_page)


def _record(entry_id: str, entry: PageEntry, definition: str) -> Record:
    return {
        "entry_id": entry_id,
        "headword_kin": entry.headword,
        "pronunciation_kin": entry.pronunciation,
        "synonym_kin": entry.synonym,
        "english_terms": entry.english_terms,
        "french_terms": entry.french_terms,
        "domain": entry.domain,
        "definition_kin": definition,
        "source_title": "Inkoranyamuga y'ikoranabuhanga",
        "source_page": entry.page,
        "source_year": 2026,
        "review_status": "auto_parsed",
        "notes": "",
    }


def parse(text: str, registry: list[Record]) -> tuple[list[Record], list[Record], list[Record]]:
    """The entries in the order of the registry, the changed definitions, and
    the entries of the book that the page rule does not find."""
    pages = clean_pages(text)
    found = [e for n, page in enumerate(pages, start=1) for e in page_entries(page, n)]
    body = find_body(pages, found, last_title_page(text))
    starts_of = book_entries(body.text)
    starts = [b.start for b in starts_of]

    # The book has some entries twice: the n-th entry of the registry with a
    # key matches the n-th entry of the parse with that key.
    by_key: dict[Key, deque[PageEntry]] = {}
    for e in found:
        key = _key(e.page, e.headword, e.pronunciation, e.english_terms, e.domain)
        by_key.setdefault(key, deque()).append(e)

    records: list[Record] = []
    changes: list[Record] = []
    covered: set[int] = set()
    for old in registry:
        same = by_key.get(_registry_key(old))
        if not same:
            raise ParseError(f"{old['entry_id']} ({old['headword_kin']}) is not found")
        entry = same.popleft()
        start = body.offset(entry.page, entry.definition_start)
        definition = read_definition(body, start, starts)
        # The book entry that holds this definition.
        covered.add(bisect.bisect_right(starts, start) - 1)
        record = _record(old["entry_id"], entry, definition.text)
        for field in FIELDS:
            if field != "definition_kin" and record[field] != old[field]:
                raise ParseError(f"{old['entry_id']}: {field} differs from the registry")
        if definition.text != old["definition_kin"]:
            changes.append(
                {
                    "entry_id": old["entry_id"],
                    "fault": fault(old["definition_kin"], definition, body),
                    "old": old["definition_kin"],
                    "new": definition.text,
                }
            )
        records.append(record)

    extra = [e for same in by_key.values() for e in same]
    if extra:
        names = ", ".join(f"{e.headword} (page {e.page})" for e in extra[:5])
        raise ParseError(f"{len(extra)} entries have no Entry ID: {names}")
    lost = [
        {"source_page": body.page_at(b.start), "headword": b.headword, "english": b.english}
        for i, b in enumerate(starts_of)
        if i not in covered
    ]
    return records, changes, lost


def main() -> None:
    parser = argparse.ArgumentParser(description="Parse the RCHA IT dictionary text into data/dictionary.json.")
    parser.add_argument("--input", required=True, help="Path to the pdftotext output")
    parser.add_argument("--registry", required=True, help="The committed entries that give the Entry IDs")
    parser.add_argument("--json-output", required=True, help="Output JSON path")
    parser.add_argument("--csv-output", required=True, help="Output CSV path")
    parser.add_argument("--report-dir", required=True, help="Folder for the changed and lost entries")
    args = parser.parse_args()

    text = Path(args.input).read_text(encoding="utf-8", errors="replace")
    registry = json.loads(Path(args.registry).read_text(encoding="utf-8"))
    try:
        records, changes, lost = parse(text, registry)
    except ParseError as error:
        sys.exit(f"error: {error}")
    write_json(Path(args.json_output), records)
    write_csv(Path(args.csv_output), records)
    report = Path(args.report_dir)
    write_json(report / "changed_definitions.json", changes)
    write_json(report / "lost_entries.json", lost)
    print(f"Parsed entries: {len(records)}")
    print(f"Changed definitions: {len(changes)} ({report / 'changed_definitions.json'})")
    print(f"Book entries that the page rule does not find: {len(lost)} ({report / 'lost_entries.json'})")
    print(f"JSON output: {args.json_output}")


if __name__ == "__main__":
    main()
