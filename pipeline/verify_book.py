#!/usr/bin/env python3
"""Check each definition of the dictionary against the text of the book.

It needs the book text, so CI does not run it; run it after the parser:

    python3 pipeline/verify_book.py --input pipeline/build/inkoranyamuga.txt \
        --old /path/to/the/dictionary.json/before/the/change

For every entry: the definition is a piece of the body of the book that
starts right after an `SH:` on the page of the entry or on the next page,
and the text after it is the next label, the start of the next entry (a
headword and a pronunciation before a label) or the end of the body. Every
field other than `definition_kin` is equal to the old file.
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
from book_text import Body, clean_pages, join_pages, last_title_page  # noqa: E402

_LABEL = r"(?:HI|Eng|ENG|EnIg|Engl|Fra?|NK|SH)\s*[:.]?"
_SH_BEFORE_RE = re.compile(r"SH\s*:\s?$", re.IGNORECASE)
_AFTER_RE = re.compile(
    rf"\s*(?:$|{_LABEL}\s"
    # A headword: a capital, then no end of a sentence (`802.11` is allowed);
    # its pronunciation (which can lack its opening bracket); then synonyms or
    # English terms without a label, and a label.
    r"|[A-ZÀ-Þ](?:[^.:;…]|\.(?=\S)){0,200}?(?:\((?:[^()]|\([^()]*\))*)?\)"
    rf"[.:,]?[^:]{{0,160}}?{_LABEL}\s)"
)


def body_of(text: str, first_page: int) -> Body:
    return join_pages(clean_pages(text), first_page, last_title_page(text))


def verify(body: Body, entries: list[dict[str, Any]], old: list[dict[str, Any]]) -> list[str]:
    """What does not agree with the book or with the old file."""
    found: list[str] = []
    if len(entries) != len(old):
        found.append(f"{len(entries)} entries, the old file has {len(old)}")
    for entry, before in zip(entries, old):
        eid = entry["entry_id"]
        for field in entry:
            if field != "definition_kin" and entry[field] != before.get(field):
                found.append(f"{eid}: {field} differs from the old file")
        definition = entry["definition_kin"]
        page = entry["source_page"]
        places = [
            m.start()
            for m in re.finditer(re.escape(definition), body.text)
            if page <= body.page_at(m.start()) <= page + 1
            and _SH_BEFORE_RE.search(body.text, max(0, m.start() - 8), m.start())
        ]
        if not places:
            found.append(f"{eid}: the definition does not follow an SH: on page {page} or {page + 1}")
        elif not any(_AFTER_RE.match(body.text, p + len(definition)) for p in places):
            found.append(f"{eid}: the book continues the definition before the next entry")
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the definitions against the book text.")
    parser.add_argument("--input", required=True, help="Path to the pdftotext output")
    parser.add_argument("--data", default=str(HERE.parent / "data" / "dictionary.json"))
    parser.add_argument("--old", required=True, help="The dictionary before the change")
    args = parser.parse_args(argv)
    entries = json.loads(Path(args.data).read_text(encoding="utf-8"))
    old = json.loads(Path(args.old).read_text(encoding="utf-8"))
    text = Path(args.input).read_text(encoding="utf-8", errors="replace")
    found = verify(body_of(text, min(e["source_page"] for e in entries)), entries, old)
    for line in found:
        print(line, file=sys.stderr)
    print(f"Entries: {len(entries)}, problems: {len(found)}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
