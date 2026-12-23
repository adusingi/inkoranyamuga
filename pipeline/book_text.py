"""The text of the book: its pages, cleaned, and the body as one text.

`pdftotext` puts a form feed between two pages. Each page has the title of
the book at the top and its page number at the bottom; a letter of the
alphabet stands on its own line where a new letter starts. The body joins
the cleaned pages with one space, so that a definition can continue on the
next page.
"""

from __future__ import annotations

import bisect
import re
from dataclasses import dataclass

HEADER_PATTERNS = (
    "INKORANYAMUGA Y’IKORANABUHANGA",
    "INKORANYAMUGA Y'IKORANABUHANGA",
)

_NUMBER_LINE_RE = re.compile(r"\d+|[ivxlcdmIVXLCDM]+|[A-Z]")


def normalize_space(text: str) -> str:
    """The text with each run of white space as one space, trimmed."""
    return re.sub(r"\s+", " ", text).strip()


def is_page_number_line(line: str) -> bool:
    """True for a page number (Arabic or Roman) or a letter of the alphabet."""
    stripped = line.strip()
    return bool(stripped) and _NUMBER_LINE_RE.fullmatch(stripped) is not None


def clean_page(page_text: str) -> str:
    """One page as one line: without its title, page number and letter."""
    page_text = page_text.replace("\u00ad", "")
    kept_lines: list[str] = []
    for raw in page_text.splitlines():
        line = raw.strip()
        if not line or line in HEADER_PATTERNS or is_page_number_line(line):
            continue
        kept_lines.append(line)
    return normalize_space(" ".join(kept_lines))


def has_title(page_text: str) -> bool:
    """True for a page with the title of the book on a line: all pages but
    the back cover."""
    return any(line.strip() in HEADER_PATTERNS for line in page_text.splitlines())


def last_title_page(text: str) -> int:
    """The number of the last page of the `pdftotext` output with the title."""
    pages = text.split("\f")
    return max((n for n, page in enumerate(pages, start=1) if has_title(page)), default=0)


def first_letter_page(text: str) -> int:
    """The number of the first page with the letter `A` on its own line: the
    first page of the entries, after the introduction."""
    pages = text.split("\f")
    lines = ((n, line.strip()) for n, page in enumerate(pages, start=1) for line in page.splitlines())
    return next((n for n, line in lines if line == "A"), 1)


def clean_pages(text: str) -> list[str]:
    """All pages of the `pdftotext` output, cleaned; page 1 is at index 0."""
    return [clean_page(page) for page in text.split("\f")]


@dataclass(frozen=True)
class Body:
    """The cleaned pages `first_page` to `last_page` as one text."""

    text: str
    first_page: int
    last_page: int
    page_starts: tuple[int, ...]

    def offset(self, page: int, offset_in_page: int) -> int:
        """The position in the body of a position in a cleaned page."""
        return self.page_starts[page - self.first_page] + offset_in_page

    def page_at(self, offset: int) -> int:
        """The page number of the position `offset` of the body."""
        return self.first_page + bisect.bisect_right(self.page_starts, offset) - 1


def join_pages(pages: list[str], first_page: int, last_page: int) -> Body:
    """The pages `first_page` to `last_page` (1-based, both included)."""
    if not 1 <= first_page <= last_page <= len(pages):
        raise ValueError(f"no pages {first_page} to {last_page} in {len(pages)} pages")
    starts: list[int] = []
    parts: list[str] = []
    length = 0
    for page in pages[first_page - 1 : last_page]:
        starts.append(length)
        parts.append(page)
        length += len(page) + 1
    return Body(" ".join(parts), first_page, last_page, tuple(starts))
