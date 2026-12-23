#!/usr/bin/env python3
"""Parse the text of the RCHA book into the entries of `data/dictionary.json`.

One rule finds the entries: `book_entries.py` gives the start of each entry
of the book, in the body of the book (the cleaned pages as one text).
`entry_fields.py` reads the fields of each entry, and `definitions.py` its
definition.

Entry IDs are public addresses. The registry (the committed
`data/dictionary.json`) gives them: an entry of the registry is the entry of
the book with the same definition (and, for two equal definitions, the same
English terms). It keeps its ID, also when its headword changes. A new entry
gets the next free number, in the order of the book. The parser stops with
an error when an entry of the registry is not found. An entry of the book
that is not complete (no headword, no domain …) is on the short list.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any

from book_entries import book_entries
from book_text import clean_pages, first_letter_page, join_pages, last_title_page
from definitions import read_definition
from entry_fields import domain_names, read_fields
from entry_files import FIELDS, write_csv, write_json

Record = dict[str, Any]
SOURCE_TITLE = "Inkoranyamuga y'ikoranabuhanga"
_ID_RE = re.compile(r"rcha-it-(\d{6})")


class ParseError(Exception):
    """The parse does not give the entries of the registry."""


def _record(entry_id: str, page: int, fields: Any, definition: str) -> Record:
    return {
        "entry_id": entry_id,
        "headword_kin": fields.headword,
        "pronunciation_kin": fields.pronunciation,
        "synonym_kin": fields.synonym,
        "english_terms": fields.english_terms,
        "french_terms": fields.french_terms,
        "domain": fields.domain,
        "definition_kin": definition,
        "source_title": SOURCE_TITLE,
        "source_page": page,
        "source_year": 2026,
        "review_status": "auto_parsed",
        "notes": "",
    }


def read_book(text: str) -> tuple[list[Record], list[Record]]:
    """The complete entries of the book, in its order and without an ID, and
    the short list of the entries that are not complete."""
    pages = clean_pages(text)
    body = join_pages(pages, first_letter_page(text), last_title_page(text))
    found = book_entries(body.text)
    starts = [b.start for b in found]
    domains = domain_names(body.text)
    complete: list[Record] = []
    short: list[Record] = []
    for i, entry in enumerate(found):
        end = starts[i + 1] if i + 1 < len(starts) else len(body.text)
        fields = read_fields(body.text[entry.start : end], domains)
        page = body.page_at(entry.start)
        if fields.problem:
            short.append({"source_page": page, "english": entry.english, "reason": fields.problem})
            continue
        definition = read_definition(body, entry.start + fields.definition_start, starts)
        complete.append(_record("", page, fields, definition.text))
    return complete, short


def _number(entry_id: str) -> int:
    match = _ID_RE.fullmatch(entry_id)
    if not match:
        raise ParseError(f"{entry_id} is not an Entry ID of the form rcha-it-000001")
    return int(match.group(1))


def give_ids(complete: list[Record], registry: list[Record]) -> list[Record]:
    """The entries with their Entry IDs, in ID order."""
    by_definition: dict[str, list[int]] = {}
    for i, record in enumerate(complete):
        by_definition.setdefault(record["definition_kin"], []).append(i)
    for old in registry:
        free = by_definition.get(old["definition_kin"], [])
        same = [i for i in free if complete[i]["english_terms"] == old["english_terms"]]
        if not free:
            raise ParseError(f"{old['entry_id']} ({old['headword_kin']}) is not found")
        i = (same or free)[0]
        free.remove(i)
        complete[i]["entry_id"] = old["entry_id"]
    last = max((_number(old["entry_id"]) for old in registry), default=0)
    for record in complete:
        if not record["entry_id"]:
            last += 1
            record["entry_id"] = f"rcha-it-{last:06d}"
    return sorted(complete, key=lambda r: _number(r["entry_id"]))


def changes(records: list[Record], registry: list[Record]) -> tuple[list[Record], list[Record]]:
    """The entries of the registry whose fields changed (with the old and new
    values), and the new entries."""
    old_by_id = {old["entry_id"]: old for old in registry}
    changed: list[Record] = []
    for record in records:
        old = old_by_id.get(record["entry_id"])
        if old is None:
            continue
        diff = {f: {"old": old.get(f), "new": record[f]} for f in FIELDS if old.get(f) != record[f]}
        if diff:
            changed.append({"entry_id": record["entry_id"], **diff})
    return changed, [r for r in records if r["entry_id"] not in old_by_id]


def parse(text: str, registry: list[Record]) -> tuple[list[Record], list[Record]]:
    """The entries in ID order, and the short list."""
    complete, short = read_book(text)
    return give_ids(complete, registry), short


def main() -> None:
    parser = argparse.ArgumentParser(description="Parse the RCHA IT dictionary text into data/dictionary.json.")
    parser.add_argument("--input", required=True, help="Path to the pdftotext output")
    parser.add_argument("--registry", required=True, help="The committed entries that give the Entry IDs")
    parser.add_argument("--json-output", required=True, help="Output JSON path")
    parser.add_argument("--csv-output", required=True, help="Output CSV path")
    parser.add_argument("--short-list", required=True, help="Output path of the short list")
    parser.add_argument("--report-dir", required=True, help="Folder for the changed and new entries")
    args = parser.parse_args()

    text = Path(args.input).read_text(encoding="utf-8", errors="replace")
    registry = json.loads(Path(args.registry).read_text(encoding="utf-8"))
    try:
        records, short = parse(text, registry)
    except ParseError as error:
        sys.exit(f"error: {error}")
    changed, new = changes(records, registry)
    write_json(Path(args.json_output), records)
    write_csv(Path(args.csv_output), records)
    about = (
        "The entries of the book that are not in data/dictionary.json, with the reason. "
        "book_entries is the number of entries of the book; check_entries.py checks that "
        "it is the number of entries in the data plus this list."
    )
    short_list = {"about": about, "book_entries": len(records) + len(short), "entries": short}
    write_json(Path(args.short_list), short_list)
    report = Path(args.report_dir)
    write_json(report / "changed_entries.json", changed)
    write_json(report / "new_entries.json", new)
    print(f"Entries: {len(records)} ({len(new)} new, {len(changed)} changed: {report})")
    print(f"Entries of the book that are not complete: {len(short)} ({args.short_list})")
    print(f"JSON output: {args.json_output}")


if __name__ == "__main__":
    main()
