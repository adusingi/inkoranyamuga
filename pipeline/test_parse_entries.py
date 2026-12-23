"""Tests of the parser on a short invented book in the form of the RCHA book.

Run from the repository root: python3 -I -m unittest discover -s pipeline
"""

from __future__ import annotations

import unittest
from typing import Any

from book_text import clean_pages
from definitions import FALSE_START, NEXT_ENTRY, PAGE_END
from page_rule import page_entries
from parse_entries import ParseError, _record, parse
from verify_book import body_of, verify

HEADER = "                 INKORANYAMUGA Y’IKORANABUHANGA\n\n\n"
LABELS = "Fr: Fra. NK: Ikoranabuhanga rya mudasobwa. SH:"


def page(number: int, *lines: str) -> str:
    """One page as `pdftotext -layout` writes it."""
    return HEADER + "\n".join(lines) + f"\n\n\n                                 {number}\n"


INTRO = page(1, "Intangiriro. Urugero: Ijambo (ijaambo). Eng: Word. Fr: Mot.")
BOOK = "\f".join(
    [
        INTRO,
        page(
            2,
            "                                 A",
            # A page end in a sentence.
            f"Agasanduku gato (agasâandukû gatô). Eng: Small box. {LABELS}",
            "Igikoresho kibika amakuru",
        ),
        page(
            3,
            "make mu gihe gito.",
            "",
            # A page end after a full stop: the next page starts a new entry.
            f"Imbeba nto (imbêba ntô). Eng: Mouse. {LABELS} Igikoresho",
            "kiyobora mudasobwa.",
        ),
        page(
            4,
            # Brackets in a definition, and a definition that ends with them.
            f"Inkoranabuhanga nshya (inkôranabûhaânga nshyâ). Eng: New software. {LABELS}",
            "Amakuru ategurwa (labels), akoreshwa na porogaramu z’ubwenge",
            "bw’ubukorano (AI).",
            "",
            # An entry without the full stop after its pronunciation.
            "Urwandiko rushya (urwaandiko rushyâ) Eng: New letter. Fr: Lettre.",
            "NK: Itumanaho koranabuhanga. SH: Ubutumwa bwoherezwa.",
            "",
            f"Igice gito (igicê gitô). Eng: Small part. {LABELS} Igice cya",
            "mudasobwa. Uburyo bwo kubika (nka dosiye). Bikorwa na mudasobwa.",
            "",
            f"Ihuza (ihuûza). Eng: Link. {LABELS} Uburyo bwo",
        ),
        # A letter of the alphabet and a page number between two parts.
        page(
            5,
            "                                 B",
            "guhuza ibintu bibiri.",
            "",
            "Bande (baandê). HI: Itsinda (itsiinda). Eng: Band. Fr: Bande.",
            "NK: Ikoranabuhanga rya mudasobwa. SH: Itsinda ry’imirongo",
        ),
        page(6, "y’amajwi."),
        "\n  RWANDA CULTURAL HERITAGE ACADEMY\n",
    ]
)


def registry_of(text: str) -> list[dict[str, Any]]:
    """The entries as the old parser wrote them: one page at a time."""
    pages = clean_pages(text)
    found = [e for n, p in enumerate(pages, start=1) for e in page_entries(p, n)]
    return [_record(f"rcha-it-{i:06d}", e, e.page_definition) for i, e in enumerate(found, start=1)]


class ParseTest(unittest.TestCase):
    def setUp(self) -> None:
        self.registry = registry_of(BOOK)
        self.records, self.changes, self.lost = parse(BOOK, self.registry)
        self.by_head = {r["headword_kin"]: r for r in self.records}

    def definition(self, head: str) -> str:
        return str(self.by_head[head]["definition_kin"])

    def test_a_page_end_in_a_sentence(self) -> None:
        self.assertEqual(self.definition("Agasanduku gato"), "Igikoresho kibika amakuru make mu gihe gito.")

    def test_a_page_end_after_a_full_stop(self) -> None:
        self.assertEqual(self.definition("Imbeba nto"), "Igikoresho kiyobora mudasobwa.")

    def test_a_letter_and_a_page_number_between_two_parts(self) -> None:
        self.assertEqual(self.definition("Ihuza"), "Uburyo bwo guhuza ibintu bibiri.")
        self.assertEqual(self.definition("Itsinda"), "Itsinda ry’imirongo y’amajwi.")

    def test_an_entry_without_the_full_stop_after_its_pronunciation(self) -> None:
        self.assertEqual(
            self.definition("Inkoranabuhanga nshya"),
            "Amakuru ategurwa (labels), akoreshwa na porogaramu z’ubwenge bw’ubukorano (AI).",
        )
        self.assertEqual(
            self.lost,
            [{"source_page": 4, "headword": "Urwandiko rushya", "english": "New letter"}],
        )

    def test_a_definition_with_brackets(self) -> None:
        self.assertEqual(
            self.definition("Igice gito"),
            "Igice cya mudasobwa. Uburyo bwo kubika (nka dosiye). Bikorwa na mudasobwa.",
        )

    def test_the_back_cover_is_not_in_a_definition(self) -> None:
        self.assertEqual(self.records[-1]["definition_kin"], "Itsinda ry’imirongo y’amajwi.")

    def test_only_the_definition_changes(self) -> None:
        self.assertEqual(len(self.records), len(self.registry))
        for old, new in zip(self.registry, self.records):
            self.assertEqual({**old, "definition_kin": ""}, {**new, "definition_kin": ""})
        faults = {c["entry_id"]: c["fault"] for c in self.changes}
        ids = {r["headword_kin"]: r["entry_id"] for r in self.records}
        self.assertEqual(
            faults,
            {
                ids["Agasanduku gato"]: PAGE_END,
                ids["Inkoranabuhanga nshya"]: NEXT_ENTRY,
                ids["Igice gito"]: FALSE_START,
                ids["Ihuza"]: PAGE_END,
                ids["Itsinda"]: PAGE_END,
            },
        )

    def test_a_second_run_changes_nothing(self) -> None:
        records, changes, _ = parse(BOOK, self.records)
        self.assertEqual(records, self.records)
        self.assertEqual(changes, [])


class RegistryTest(unittest.TestCase):
    def test_an_entry_of_the_registry_that_is_not_found_stops_the_parse(self) -> None:
        registry = registry_of(BOOK)
        registry[1] = {**registry[1], "headword_kin": "Imbeba nini"}
        with self.assertRaisesRegex(ParseError, "rcha-it-000002 \\(Imbeba nini\\) is not found"):
            parse(BOOK, registry)

    def test_another_field_that_differs_stops_the_parse(self) -> None:
        registry = registry_of(BOOK)
        registry[0] = {**registry[0], "french_terms": ["Boîte"]}
        with self.assertRaisesRegex(ParseError, "rcha-it-000001: french_terms differs"):
            parse(BOOK, registry)

    def test_an_entry_without_an_id_stops_the_parse(self) -> None:
        with self.assertRaisesRegex(ParseError, "1 entries have no Entry ID: Itsinda"):
            parse(BOOK, registry_of(BOOK)[:-1])

    def test_an_entry_that_the_book_has_twice_keeps_its_order(self) -> None:
        twice = BOOK.replace("Bikorwa na mudasobwa.", "Bikorwa na mudasobwa. " + "Ihuza (ihuûza). Eng: Link. " + LABELS + " Ubundi buryo.")
        registry = registry_of(twice)
        records, _, _ = parse(twice, registry)
        links = [r for r in records if r["headword_kin"] == "Ihuza"]
        self.assertEqual(
            [r["definition_kin"] for r in links],
            ["Ubundi buryo.", "Uburyo bwo guhuza ibintu bibiri."],
        )


class VerifyTest(unittest.TestCase):
    def test_the_new_definitions_agree_with_the_book_and_the_old_ones_do_not(self) -> None:
        registry = registry_of(BOOK)
        records, _, _ = parse(BOOK, registry)
        body = body_of(BOOK, 2)
        self.assertEqual(verify(body, records, registry), [])
        cut = {line.split(":")[0] for line in verify(body, registry, registry)}
        heads = {r["entry_id"]: r["headword_kin"] for r in records}
        self.assertEqual({heads[i] for i in cut}, {"Agasanduku gato", "Ihuza", "Itsinda"})

    def test_another_field_that_differs_from_the_old_file(self) -> None:
        registry = registry_of(BOOK)
        records, _, _ = parse(BOOK, registry)
        old = [{**registry[0], "domain": "Isakazamakuru."}, *registry[1:]]
        found = verify(body_of(BOOK, 2), records, old)
        self.assertEqual(found, ["rcha-it-000001: domain differs from the old file"])


if __name__ == "__main__":
    unittest.main()
