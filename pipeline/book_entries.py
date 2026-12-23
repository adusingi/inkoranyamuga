"""Where each entry of the book starts, in the body of the book.

Each entry of the book has one English label (`Eng:`; also `ENG:`, `EnIg:`,
`Engl:`), or, in three entries, English terms without a label before `Fr:`. Before it stand the
headword and its pronunciation in brackets, and sometimes one or more
synonyms (`HI:`) with their pronunciation. The book does not always put a
full stop after a pronunciation, and it writes some labels with a full stop
(`HI.`, `NK.`) or without a colon (`NK Ikoranabuhanga`). The start of an
entry is the first word of its headword; when an entry has no headword, it
starts at its first label.
"""

from __future__ import annotations

import re
import unicodedata
from dataclasses import dataclass

# The labels as the book writes them, also the faulty forms.
LABEL_RE = re.compile(
    r"\b(?:(?P<hi>HI)\s*[:.]|(?P<eng>Eng|ENG|EnIg|Engl)\s*:|(?P<fr>Fra?)\b\s*:?"
    r"|(?P<nk>NK)\b\s*[:.]?|(?P<sh>SH)\b\s*:?)"
)
# A pronunciation at the end of the text before a label; one level of
# brackets inside it (`mu(rî)`).
_PRON_RE = re.compile(r"\((?P<pron>(?:[^()]|\([^()]*\))*)\)\s*[.:,]?\s*$")
# A text in brackets, with one level of brackets inside it.
_GROUP_RE = re.compile(r"\((?:[^()]|\([^()]*\))*\)")
# A pronunciation that lost its opening bracket in the book.
_HALF_PRON_RE = re.compile(r"\)\s*[.:,]?\s*$")
# The end of a sentence or of a list before a headword.
_BOUNDARY_RE = re.compile(r"(?:[.…;:!?]|\.\))\s+")
_WORD_RE = re.compile(r"\S+")
# More words than this before a pronunciation of n words, plus n, mean
# that the definition before it has no full stop at its end.
_SLACK_WORDS = 6


@dataclass(frozen=True)
class BookEntry:
    """One entry of the book: where it starts and its first English term."""

    start: int
    headword: str
    english: str


def fold_word(word: str) -> str:
    """A word without tone marks, apostrophes and double letters."""
    plain = unicodedata.normalize("NFD", word.lower())
    plain = "".join(c for c in plain if not unicodedata.combining(c))
    plain = re.sub(r"[^a-z0-9]", "", plain)
    return re.sub(r"(.)\1+", r"\1", plain)


def _first_capital(text: str, offset: int) -> int:
    """The first word of `text[offset:]` that starts with a capital or a digit."""
    for word in _WORD_RE.finditer(text, offset):
        if word.group()[0].isupper() or word.group()[0].isdigit():
            return word.start()
    return offset


def head_start(region: str) -> int | None:
    """Where the headword starts in `region`, the text between the last label
    of the entry before and the first label of this entry; None when the
    entry has no headword."""
    pron = _PRON_RE.search(region)
    half = None if pron else _HALF_PRON_RE.search(region)
    end = pron.start() if pron else half.start() if half else len(region)
    before = region[:end]
    boundaries = [m.end() for m in _BOUNDARY_RE.finditer(before)]
    start = _first_capital(before, boundaries[-1] if boundaries else 0)
    if not before[start:].strip():
        return None
    if pron:
        pron_words = pron.group("pron").split()
        words = list(_WORD_RE.finditer(before, start))
        if pron_words and len(words) > len(pron_words) + _SLACK_WORDS:
            # The definition before has no full stop: the headword starts at
            # the word that its pronunciation starts with.
            first = fold_word(pron_words[0])
            for word in reversed(words):
                if word.group()[0].isupper() and fold_word(word.group()) == first:
                    return word.start()
    return start


def synonym_start(text: str) -> int | None:
    """Where a headword and its pronunciation start at the end of `text`, when
    they are the same words without tone marks; None if not.

    The book leaves out `HI:` before some synonyms
    (`Inyakiramajwi remezo (inyâkiiramâjwi remezo). Umunara ... Eng:`). A
    definition that ends with a text in brackets (`... ubukorano (AI).`) does
    not pass this test.
    """
    pron = _PRON_RE.search(text)
    start = head_start(text)
    if not pron or start is None:
        return None
    head = text[start : pron.start()].split()
    spoken = pron.group("pron").split()
    same = len(head) == len(spoken) and all(fold_word(a) == fold_word(b) for a, b in zip(head, spoken))
    return start if same else None


def _anchors(labels: list[re.Match[str]]) -> list[int]:
    """The label that each entry has once: its English label, or its French
    label when the book gives the English terms without a label (then the
    label before it, after any synonyms, is the `SH:` of the entry before)."""
    kinds = [label.lastgroup for label in labels]
    found: list[int] = []
    for i, kind in enumerate(kinds):
        before = i - 1
        while before >= 0 and kinds[before] == "hi":
            before -= 1
        if kind == "eng" or (kind == "fr" and before >= 0 and kinds[before] == "sh"):
            found.append(i)
    return found


def book_entries(body: str) -> list[BookEntry]:
    """The entries of the book in `body`, in their order."""
    labels = list(LABEL_RE.finditer(body))
    found: list[BookEntry] = []
    for idx in _anchors(labels):
        label = labels[idx]
        first = idx
        while first > 0 and labels[first - 1].lastgroup == "hi":
            first -= 1
        region_start = labels[first - 1].end() if first > 0 else 0
        region_end = labels[first].start()
        english_start = label.end()
        if label.lastgroup == "fr":
            # `Head (pron). English terms. Fr:`: the English terms start after
            # the last bracket; without synonyms, the head ends there too.
            text_start = labels[idx - 1].end() if first < idx else region_start
            groups = list(_GROUP_RE.finditer(body, text_start, label.start()))
            if groups:
                english_start = groups[-1].end()
                if first == idx:
                    region_end = english_start
        offset = head_start(body[region_start:region_end])
        start = region_start + offset if offset is not None else labels[first].start()
        while (synonym := synonym_start(body[region_start:start])) is not None:
            start = region_start + synonym
        # The headword alone: without its pronunciation or a synonym after it.
        head = body[start:region_end].split(" (")[0].strip(" .")
        english_end = labels[idx + 1].start() if idx + 1 < len(labels) else len(body)
        english = body[english_start:english_end].split(";")[0].strip(" .")
        found.append(BookEntry(start, head, english))
    return found
