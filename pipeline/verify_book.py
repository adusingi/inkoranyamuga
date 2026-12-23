#!/usr/bin/env python3
"""Check each definition of the dictionary against the text of the book.

It needs the book text, so CI does not run it; run it after the parser:

    python3 pipeline/verify_book.py --input pipeline/build/inkoranyamuga.txt \
        --old /path/to/the/dictionary.json/before/the/change

- The entries of the book are the entries of the data and of the short list
  (`short_list.json`).
- For every entry: the definition is a piece of the body of the book that
  starts right after an `SH:` (or, when the book has no `SH:`, after the
  domain) on the page of the entry or on the next page, and the text after
  it is the next label, the start of the next entry (a headword and a
  pronunciation before a label) or the end of the body.
- Each entry of the old file keeps its ID: the entry with that ID has the
  same definition and page. (The other fields can change: the headword is
  now the main term of the book.)
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from book_entries import book_entries  # noqa: E402
from book_text import Body, clean_pages, first_letter_page, join_pages, last_title_page  # noqa: E402

_LABEL = r"(?:HI|Eng|ENG|EnIg|Engl|Fra?|NK|SH)\s*[:.]?"
_SH_BEFORE_RE = re.compile(r"(?:\bSH\s*:?\s?|NK\s*:[^:]{3,60}\.\s)$", re.IGNORECASE)
_AFTER_RE = re.compile(
    rf"\s*(?:$|{_LABEL}\s"
    # A headword: a capital, then no end of a sentence (`802.11` is allowed);
    # its pronunciation (which can lack its opening bracket); then synonyms or
    # English terms without a label, and a label.
    r"|[A-ZÀ-Þ](?:[^.:;…]|\.(?=\S)){0,200}?(?:\((?:[^()]|\([^()]*\))*)?\)"
    rf"[.:,]?[^:]{{0,160}}?{_LABEL}\s)"
)


def body_of(text: str) -> Body:
    return join_pages(clean_pages(text), first_letter_page(text), last_title_page(text))


def verify(
    body: Body, entries: list[dict[str, Any]], old: list[dict[str, Any]], short: list[dict[str, Any]]
) -> list[str]:
    """What does not agree with the book or with the old file."""
    found: list[str] = []
    in_book = len(book_entries(body.text))
    if in_book != len(entries) + len(short):
        found.append(f"the book has {in_book} entries; the data {len(entries)}, the short list {len(short)}")
    by_id = {e["entry_id"]: e for e in entries}
    for before in old:
        now = by_id.get(before["entry_id"], {})
        for field in ("definition_kin", "source_page"):
            if now.get(field) != before[field]:
                found.append(f"{before['entry_id']}: {field} differs from the old file")
    for entry in entries:
        eid = entry["entry_id"]
        definition = entry["definition_kin"]
        page = entry["source_page"]
        places = [
            m.start()
            for m in re.finditer(re.escape(definition), body.text)
            if page <= body.page_at(m.start()) <= page + 1
            and _SH_BEFORE_RE.search(body.text, max(0, m.start() - 80), m.start())
        ]
        if not places:
            found.append(f"{eid}: the definition does not follow SH: on page {page} or {page + 1}")
        elif not any(_AFTER_RE.match(body.text, p + len(definition)) for p in places):
            found.append(f"{eid}: the book continues the definition before the next entry")
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the definitions against the book text.")
    parser.add_argument("--input", required=True, help="Path to the pdftotext output")
    parser.add_argument("--data", default=str(HERE.parent / "data" / "dictionary.json"))
    parser.add_argument("--old", required=True, help="The dictionary before the change")
    parser.add_argument("--short-list", default=str(HERE / "short_list.json"))
    args = parser.parse_args(argv)
    entries = json.loads(Path(args.data).read_text(encoding="utf-8"))
    old = json.loads(Path(args.old).read_text(encoding="utf-8"))
    short = json.loads(Path(args.short_list).read_text(encoding="utf-8"))["entries"]
    text = Path(args.input).read_text(encoding="utf-8", errors="replace")
    found = verify(body_of(text), entries, old, short)
    for line in found:
        print(line, file=sys.stderr)
    print(f"Entries: {len(entries)}, problems: {len(found)}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
