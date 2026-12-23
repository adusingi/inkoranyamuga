#!/usr/bin/env python3
"""Check the entries of `data/dictionary.json` without the book.

- The number of entries is the number of entries of the book less the short
  list (`short_list.json`, written by the parser).
- Each Entry ID has the form `rcha-it-000001` and is the number of its
  place in the file: no ID is twice, none is missing.
- No headword, pronunciation, synonym, term or domain holds a label of the
  book (`HI:`, `Eng:`, `Fr:`, `NK:`, `SH:`).
- No headword is also an English or French term of its own entry, except
  the known ones in `term_headwords.json`: the old parser took some English
  texts for a headword.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
_LABEL_RE = re.compile(r"\b(?:HI|Eng|ENG|EnIg|Engl|Fra?|NK|SH)\s*[:.](?:\s|$)")
_TEXT_FIELDS = ("headword_kin", "pronunciation_kin", "synonym_kin", "domain")


def key(text: str) -> str:
    """A text without case and with one space for each run of white space."""
    return " ".join(text.lower().split())


def problems(entries: list[dict[str, Any]], short_list: dict[str, Any], known: set[str]) -> list[str]:
    """What is wrong with `entries`; empty when all is well."""
    found: list[str] = []
    expected = short_list["book_entries"] - len(short_list["entries"])
    if len(entries) != expected:
        found.append(f"{len(entries)} entries; the book has {expected} complete entries")
    for place, entry in enumerate(entries, start=1):
        eid = entry["entry_id"]
        if eid != f"rcha-it-{place:06d}":
            found.append(f"{eid}: entry {place} of the file must have the ID rcha-it-{place:06d}")
        texts = [entry[f] for f in _TEXT_FIELDS] + entry["english_terms"] + entry["french_terms"]
        for text in texts:
            if label := _LABEL_RE.search(text):
                found.append(f"{eid}: the label {label.group().strip()!r} is in {text!r}")
        terms = {key(t) for t in entry["english_terms"] + entry["french_terms"]}
        if key(entry["headword_kin"]) in terms and eid not in known:
            found.append(f"{eid}: the headword {entry['headword_kin']!r} is also a term of the entry")
    for eid in sorted(known - {e["entry_id"] for e in entries}):
        found.append(f"{eid}: in the known list, but not in the data")
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the entries of the dictionary data.")
    parser.add_argument("--input", default=str(HERE.parent / "data" / "dictionary.json"))
    parser.add_argument("--short-list", default=str(HERE / "short_list.json"))
    parser.add_argument("--known", default=str(HERE / "term_headwords.json"))
    args = parser.parse_args(argv)
    entries = json.loads(Path(args.input).read_text(encoding="utf-8"))
    short_list = json.loads(Path(args.short_list).read_text(encoding="utf-8"))
    known = json.loads(Path(args.known).read_text(encoding="utf-8"))["entries"]
    found = problems(entries, short_list, {k["entry_id"] for k in known})
    for line in found:
        print(line, file=sys.stderr)
    print(f"Entries: {len(entries)}, problems: {len(found)}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
