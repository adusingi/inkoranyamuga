"""The files that the parser writes: the entries as JSON and as CSV."""

from __future__ import annotations

import csv
import json
from pathlib import Path
from typing import Any

# The fields of an entry, in the order of `data/dictionary.json`.
FIELDS = (
    "entry_id",
    "headword_kin",
    "pronunciation_kin",
    "synonym_kin",
    "english_terms",
    "french_terms",
    "domain",
    "definition_kin",
    "source_title",
    "source_page",
    "source_year",
    "review_status",
    "notes",
)


def write_json(path: Path, payload: Any) -> None:
    """`payload` as JSON in the form of `data/dictionary.json`."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")


def write_csv(path: Path, entries: list[dict[str, Any]]) -> None:
    """The entries as CSV; a list of terms is joined with ` | `."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=FIELDS)
        writer.writeheader()
        for entry in entries:
            row = {k: " | ".join(v) if isinstance(v, list) else v for k, v in entry.items()}
            writer.writerow(row)
