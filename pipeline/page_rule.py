"""The rule that found the 1,356 entries of `data/dictionary.json`.

The rule reads one page at a time. An entry starts with a headword and its
pronunciation in brackets, followed by a full stop; it is kept when it has
the labels `Eng:`, `NK:` and `SH:` before the next start on the same page.
The rule gives the headword, the pronunciation, the synonym, the English and
French terms and the domain of each entry. These fields and the Entry IDs
are public, so the rule stays as it is; known faults (a synonym found as the
headword, entries that it does not find) are for another change.

The definition is not taken from here: `definitions.py` reads it from the
whole body, because a page end or the start of an entry without a full stop
cuts it.
"""

from __future__ import annotations

import re
from dataclasses import dataclass

from book_text import normalize_space

LABELS = ("HI", "Eng", "Fr", "Fra", "NK", "SH")
_LABELS_ALT = "|".join(LABELS)

ENTRY_START_RE = re.compile(
    r"(?P<head>[A-ZÀ-ÖØ-Þ][^().\n:]{1,140}?)\s*\((?P<pron>[^)]+)\)\.\s*"
)


@dataclass(frozen=True)
class PageEntry:
    """One entry that the page rule finds."""

    page: int
    headword: str
    pronunciation: str
    synonym: str
    english_terms: list[str]
    french_terms: list[str]
    domain: str
    # The definition as this rule reads it: the end of the page cuts it.
    page_definition: str
    # Where the text after `SH:` starts, in the cleaned page.
    definition_start: int


def _label_match(segment: str, label_pattern: str) -> re.Match[str] | None:
    pattern = rf"(?:{label_pattern})\s*:\s*(.*?)\s*(?=(?:{_LABELS_ALT})\s*:|$)"
    return re.search(pattern, segment, flags=re.IGNORECASE)


def extract_label(segment: str, label_pattern: str) -> str:
    """The value of the first label `label_pattern` in `segment`."""
    match = _label_match(segment, label_pattern)
    return normalize_space(match.group(1)) if match else ""


def split_terms(text: str) -> list[str]:
    """The terms of a label value, which `;` separates."""
    if not text:
        return []
    terms = [normalize_space(part.strip(" .")) for part in text.split(";")]
    return [term for term in terms if term]


def page_entries(cleaned: str, page: int) -> list[PageEntry]:
    """The entries that the rule finds on one cleaned page."""
    if "Eng:" not in cleaned or "NK:" not in cleaned:
        return []
    starts = list(ENTRY_START_RE.finditer(cleaned))
    found: list[PageEntry] = []
    for idx, match in enumerate(starts):
        start_pos = match.start()
        end_pos = starts[idx + 1].start() if idx + 1 < len(starts) else len(cleaned)
        segment = cleaned[start_pos:end_pos].strip()
        # A valid entry has at least an English term, a domain and a definition.
        if not all(label + ":" in segment for label in ("Eng", "NK", "SH")):
            continue
        headword = normalize_space(match.group("head"))
        english_terms = split_terms(extract_label(segment, "Eng"))
        domain = extract_label(segment, "NK")
        sh = _label_match(segment, "SH")
        definition = normalize_space(sh.group(1)) if sh else ""
        if not headword or not english_terms or not domain or not definition or not sh:
            continue
        found.append(
            PageEntry(
                page=page,
                headword=headword,
                pronunciation=normalize_space(match.group("pron")),
                synonym=extract_label(segment, "HI"),
                english_terms=english_terms,
                french_terms=split_terms(extract_label(segment, "Fr(?:a)?")),
                domain=domain,
                page_definition=definition,
                # The match starts with a letter, so `segment` starts at `start_pos`.
                definition_start=start_pos + sh.start(1),
            )
        )
    return found
