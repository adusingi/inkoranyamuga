"""The definition of an entry, read from the body of the book.

A definition starts after the `SH:` of its entry. It ends at the first of:
the next label (`HI:`, `Eng:`, `Fr:`, `Fra:`, `NK:`, `SH:`; an entry with
two meanings keeps the first one, as before) and the start of the next
entry of the book. The end of a page does not end it.
"""

from __future__ import annotations

import bisect
import re
from dataclasses import dataclass

from book_text import Body, normalize_space

LABELS = ("HI", "Eng", "Fr", "Fra", "NK", "SH")
_NEXT_LABEL_RE = re.compile(rf"(?:{'|'.join(LABELS)})\s*:", re.IGNORECASE)


@dataclass(frozen=True)
class Definition:
    """A definition and where it is in the body."""

    text: str
    start: int
    end: int


def read_definition(body: Body, start: int, entry_starts: list[int]) -> Definition:
    """The definition that starts at `start` in the body.

    `entry_starts` holds the start of each entry of the book, in order.
    """
    label = _NEXT_LABEL_RE.search(body.text, start)
    end = label.start() if label else len(body.text)
    following = bisect.bisect_right(entry_starts, start)
    if following < len(entry_starts):
        end = min(end, entry_starts[following])
    return Definition(normalize_space(body.text[start:end]), start, end)
