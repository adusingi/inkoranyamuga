"""The fields of one entry of the book, read from its text.

An entry of the book is the text from its start (see `book_entries.py`) to
the start of the next entry:

    Head (pron). HI: Syn (pron). Eng: Terms. Fr: Termes. NK: Domain. SH: Definition.

The headword is the main term of the book: the first name with its
pronunciation. What follows `HI:` is the synonym. A second name with its
pronunciation before the first label is a synonym without `HI:`. When an
entry has more than one synonym text, they are joined with `; `, the form
of `Incapisho (incapiisho); buto yo gusohora (buto yô gusohora).` The text
of each field is the text of the book; only the white space is one space.

Some headwords of the book have dashes that fill the line:
`Ururimi----nyubakankoranabuhanga----`. Their pronunciation has a space
where the dashes between the words are, and nothing at the end, so the
headword does too (`without_fill_dashes`). A hyphen inside a word stays.

Some entries of the book miss the label of a part. When the part is there,
it is read by its place: English terms before `Fr:` without `Eng:`, a known
domain name at the end of the French terms without `NK:`, a definition
after the domain without `SH:`. An entry without a headword, English terms,
a domain or a definition is not complete (`EntryFields.problem`).
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

from book_entries import LABEL_RE
from book_text import normalize_space

# A text in brackets, with one level of brackets inside it.
_GROUP_RE = re.compile(r"\((?:[^()]|\([^()]*\))*\)")
# A pronunciation that lost its opening bracket: `Intemberezi inteemberezi).`
_HALF_RE = re.compile(r"^(?P<head>.*?\S)\s+(?P<pron>[^\s()]+)\)\s*[.:,]?\s*$")
# The domain names after `NK:` in the book, with their full stop.
_DOMAIN_RE = re.compile(r"\bNK\b\s*[:.]?\s*(?P<name>[^.:]{3,80}\.)")
# Fill dashes: two or more hyphens, or a long dash between two letters.
_FILL_INSIDE_RE = re.compile(r"(?<=\w)(?:-{2,}|—)(?=\w)")
_FILL_END_RE = re.compile(r"(?<=\w)-{2,}$")


@dataclass
class EntryFields:
    """The fields of one entry; `problem` says why it is not complete."""

    headword: str = ""
    pronunciation: str = ""
    synonym: str = ""
    english_terms: list[str] = field(default_factory=list)
    french_terms: list[str] = field(default_factory=list)
    domain: str = ""
    # Where the definition starts in the text of the entry; -1 for none.
    definition_start: int = -1
    # The parts that the book gives without their label.
    notes: list[str] = field(default_factory=list)
    problem: str = ""


def split_terms(text: str) -> list[str]:
    """The terms of a label value, which `;` separates."""
    terms = [normalize_space(part.strip(" .")) for part in text.split(";")]
    return [term for term in terms if term]


def without_fill_dashes(headword: str) -> str:
    """The headword with one space for fill dashes between words, none at the end."""
    return _FILL_END_RE.sub("", _FILL_INSIDE_RE.sub(" ", headword))


def domain_names(body: str) -> frozenset[str]:
    """The domain names that the book writes after `NK:`."""
    return frozenset(normalize_space(m.group("name")) for m in _DOMAIN_RE.finditer(body))


def names(region: str) -> list[tuple[str, str]]:
    """The pairs (name, pronunciation) of a text `Name (pron). Name (pron).`

    Brackets inside a word (`mu(ri)`) are part of the name. A pronunciation
    without its opening bracket, or a name without brackets, gives one pair.
    """
    found: list[tuple[str, str]] = []
    rest = 0
    for group in _GROUP_RE.finditer(region):
        open_at = group.start()
        if region[open_at - 1 : open_at] == "(":
            open_at -= 1  # `Imbarabice ((imbârabîce).`: one bracket too many
        if open_at > 0 and region[open_at - 1].isalnum():
            continue  # brackets inside a word: `mu(ri)`
        name = region[rest:open_at]
        pron = group.group()[1:-1]
        if (cut := name.rfind("(")) > name.rfind(")"):
            # `Umuryango (umuryaango (W3C).`: the pronunciation has no
            # closing bracket of its own.
            name, pron = name[:cut], name[cut + 1 :] + group.group()
        name = normalize_space(name).strip(" .,;:")
        if name:
            found.append((name, normalize_space(pron)))
        rest = group.end()
    tail = normalize_space(region[rest:])
    if tail.strip(" .,;:"):
        half = _HALF_RE.match(tail)
        found.append((half.group("head"), half.group("pron")) if half else (tail.strip(" .,;:"), ""))
    return found


def join_synonyms(texts: list[str]) -> str:
    """Synonym texts as one: `A (a). ` and `B (b).` give `A (a); B (b).`"""
    texts = [t for t in texts if t]
    return "; ".join([t.rstrip(" .;") for t in texts[:-1]] + texts[-1:])


def _ends_with_domain(text: str, domains: frozenset[str]) -> str | None:
    return max((d for d in domains if text.endswith(" " + d)), key=len, default=None)


def _starts_with_domain(text: str, domains: frozenset[str]) -> str | None:
    return max((d for d in domains if text.startswith(d + " ")), key=len, default=None)


def read_fields(text: str, domains: frozenset[str]) -> EntryFields:
    """The fields of the entry `text`; `domains` from `domain_names`."""
    out = EntryFields()
    labels = list(LABEL_RE.finditer(text))
    kinds = [label.lastgroup for label in labels]
    ends = [label.start() for label in labels[1:]] + [len(text)]
    head_end = labels[0].start() if labels else len(text)
    synonyms: list[str] = []
    english = ""
    for label, kind, end in zip(labels, kinds, ends):
        value = normalize_space(text[label.end() : end])
        if kind == "hi":
            synonyms.append(value)
        elif kind == "eng" and not english:
            english = value
        elif kind == "fr" and not out.french_terms:
            if "eng" not in kinds:
                # `Head (pron). English terms. Fr:`: the English terms start
                # after the last bracket before the label.
                last_hi = max((i for i, k in enumerate(kinds) if k == "hi"), default=-1)
                start = labels[last_hi].end() if last_hi >= 0 else 0
                groups = list(_GROUP_RE.finditer(text, start, label.start()))
                cut = groups[-1].end() if groups else label.start()
                english = normalize_space(text[cut : label.start()]).strip(" .")
                if last_hi >= 0:
                    synonyms[-1] = normalize_space(text[start:cut])
                else:
                    head_end = cut
                out.notes.append("English terms without Eng:")
            if "nk" not in kinds and (domain := _ends_with_domain(value, domains)):
                value, out.domain = value[: -len(domain)], domain
                out.notes.append("domain without NK:")
            out.french_terms = split_terms(value)
        elif kind == "nk" and not out.domain:
            if "sh" not in kinds and (domain := _starts_with_domain(value, domains)):
                out.domain = domain
                definition = text.index(domain, label.end()) + len(domain)
                out.definition_start = definition + len(text[definition:]) - len(text[definition:].lstrip())
                out.notes.append("definition without SH:")
            else:
                out.domain = value
        elif kind == "nk":
            out.notes.append(f"a second domain, not kept: {value}")
        elif kind == "sh" and out.definition_start < 0:
            after = text[label.end() :]
            out.definition_start = label.end() + len(after) - len(after.lstrip())
    out.english_terms = split_terms(english)
    pairs = names(text[:head_end])
    if pairs:
        out.headword, out.pronunciation = pairs[0]
        out.headword = without_fill_dashes(out.headword)
        if extra := [f"{n} ({p})" if p else n for n, p in pairs[1:]]:
            # A synonym without `HI:` gets the end of a synonym after `HI:`.
            synonyms.insert(0, "; ".join(extra) + ".")
            out.notes.append("synonym without HI:")
    out.synonym = join_synonyms(synonyms)
    if not out.headword:
        out.problem = "no headword"
    elif not out.english_terms:
        out.problem = "no English term"
    elif not out.domain:
        out.problem = "no domain"
    elif out.definition_start < 0 or not text[out.definition_start :].strip():
        out.problem = "no definition"
    return out
