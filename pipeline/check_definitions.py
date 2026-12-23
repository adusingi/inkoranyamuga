#!/usr/bin/env python3
"""Check the definitions of `data/dictionary.json` without the book.

- No definition holds a label of the book (`HI`, `Eng`, `Fr`, `NK`, `SH`).
- No definition holds the headword and the pronunciation of another entry
  (see `head_and_pronunciations`).
- The definitions without a full stop at the end are the known ones in
  `open_definitions.json`, each checked against the book.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
# Run as `python3 -I`: the folder of this script is not on the path.
sys.path.insert(0, str(HERE))
from book_entries import fold_word  # noqa: E402
_LABEL_RE = re.compile(r"\b(?:HI|Eng|ENG|EnIg|Engl|Fr|Fra|NK|SH)\b")
# A text in brackets, with one level of brackets inside it.
_GROUP_RE = re.compile(r"\((?P<pron>(?:[^()]|\([^()]*\))*)\)")
_SENTENCE_RE = re.compile(r"[.…;:]\s")
_TONE_RE = re.compile(r"[âêîôûÂÊÎÔÛ]")
# `Intemberezi inteemberezi).`: a pronunciation without its opening bracket.
_HALF_PRON_RE = re.compile(r"(?P<head>\S+) (?P<pron>[^\s()]+)\)\.?$")


def _same_words(head: str, pron: str) -> bool:
    words, spoken = head.split(), pron.split()
    tail = words[-len(spoken) :] if spoken and len(spoken) <= len(words) else []
    return bool(tail) and all(fold_word(a) == fold_word(b) for a, b in zip(tail, spoken))


def head_and_pronunciations(text: str) -> list[str]:
    """The texts `Headword (pronunciation)` in `text`: words that start a
    sentence with a capital, then a text in brackets with tone marks or with
    the same words as the words before it."""
    found: list[str] = []
    for group in _GROUP_RE.finditer(text):
        if group.start() > 0 and not text[group.start() - 1].isspace():
            continue  # brackets inside a word: `mu(ri)`
        before = text[: group.start()]
        sentences = list(_SENTENCE_RE.finditer(before))
        head = before[sentences[-1].end() if sentences else 0 :].strip()
        pron = group.group("pron")
        if head[:1].isupper() and (_TONE_RE.search(pron) or _same_words(head, pron)):
            found.append(f"{head} {group.group()}")
    half = _HALF_PRON_RE.search(text)
    if half and text.count("(") < text.count(")"):
        if fold_word(half.group("head")) == fold_word(half.group("pron")):
            found.append(half.group())
    return found


def problems(entries: list[dict[str, Any]], known: list[dict[str, str]]) -> list[str]:
    """What is wrong with the definitions of `entries`; empty when all is well."""
    found: list[str] = []
    known_ends = {k["entry_id"]: k["ends_with"] for k in known}
    open_ids: set[str] = set()
    for entry in entries:
        eid, text = entry["entry_id"], entry["definition_kin"]
        if not text:
            found.append(f"{eid}: the definition is empty")
            continue
        if label := _LABEL_RE.search(text):
            found.append(f"{eid}: the label {label.group()!r} is in the definition")
        for piece in head_and_pronunciations(text):
            found.append(f"{eid}: a headword and its pronunciation: {piece!r}")
        if not text.endswith("."):
            open_ids.add(eid)
            end = known_ends.get(eid)
            if end is None:
                found.append(f"{eid}: no full stop at the end, and not in the known list")
            elif not text.endswith(end):
                found.append(f"{eid}: the definition does not end with {end!r}")
    for eid in sorted(set(known_ends) - open_ids):
        found.append(f"{eid}: in the known list, but its definition ends with a full stop")
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the definitions of the dictionary data.")
    parser.add_argument("--input", default=str(HERE.parent / "data" / "dictionary.json"))
    parser.add_argument("--known", default=str(HERE / "open_definitions.json"))
    args = parser.parse_args(argv)
    entries = json.loads(Path(args.input).read_text(encoding="utf-8"))
    known = json.loads(Path(args.known).read_text(encoding="utf-8"))["entries"]
    found = problems(entries, known)
    for line in found:
        print(line, file=sys.stderr)
    print(f"Definitions: {len(entries)}, problems: {len(found)}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
