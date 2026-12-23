"""Tests of the parser on a short invented book in the form of the RCHA book.

Run from the repository root: python3 -I -m unittest discover -s pipeline
"""

from __future__ import annotations

import unittest
from typing import Any

from parse_entries import ParseError, changes, parse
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
            # A synonym after HI:; a page end after a full stop.
            f"Imbeba nto (imbêba ntô). HI: Akabeba (akabêba). Eng: Mouse. {LABELS} Igikoresho",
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
        page(
            6,
            "y’amajwi.",
            # An entry without a headword: on the short list.
            f"Eng: Proxy. {LABELS} Sisitemu ihuza.",
            # A domain without its label.
            "Bayiti (bayîti). Eng: Byte. Fr: Octet. Ikoranabuhanga rya mudasobwa. SH: Ingano.",
        ),
        "\n  RWANDA CULTURAL HERITAGE ACADEMY\n",
    ]
)

# The registry as the old parser wrote it: it took the synonym `Akabeba`
# for the headword, and it did not find `Urwandiko rushya`, `Bande` and
# `Bayiti`.
OLD = [
    ("Agasanduku gato", ["Small box"], "Igikoresho kibika amakuru make mu gihe gito.", 2),
    ("Akabeba", ["Mouse"], "Igikoresho kiyobora mudasobwa.", 3),
    ("Inkoranabuhanga nshya", ["New software"], "Amakuru ategurwa (labels), akoreshwa na porogaramu z’ubwenge bw’ubukorano (AI).", 4),
    ("Igice gito", ["Small part"], "Igice cya mudasobwa. Uburyo bwo kubika (nka dosiye). Bikorwa na mudasobwa.", 4),
    ("Ihuza", ["Link"], "Uburyo bwo guhuza ibintu bibiri.", 4),
]


def registry() -> list[dict[str, Any]]:
    return [
        {"entry_id": f"rcha-it-{i:06d}", "headword_kin": h, "english_terms": e, "definition_kin": d, "source_page": p}
        for i, (h, e, d, p) in enumerate(OLD, start=1)
    ]


class ParseTest(unittest.TestCase):
    def setUp(self) -> None:
        self.records, self.short = parse(BOOK, registry())
        self.by_head = {r["headword_kin"]: r for r in self.records}

    def field(self, head: str, name: str = "definition_kin") -> Any:
        return self.by_head[head][name]

    def test_a_page_end_in_a_sentence(self) -> None:
        self.assertEqual(self.field("Agasanduku gato"), "Igikoresho kibika amakuru make mu gihe gito.")

    def test_a_page_end_after_a_full_stop(self) -> None:
        self.assertEqual(self.field("Imbeba nto"), "Igikoresho kiyobora mudasobwa.")

    def test_a_letter_and_a_page_number_between_two_parts(self) -> None:
        self.assertEqual(self.field("Ihuza"), "Uburyo bwo guhuza ibintu bibiri.")
        self.assertEqual(self.field("Bande"), "Itsinda ry’imirongo y’amajwi.")

    def test_an_entry_without_the_full_stop_after_its_pronunciation(self) -> None:
        self.assertEqual(self.field("Urwandiko rushya", "english_terms"), ["New letter"])
        self.assertEqual(self.field("Urwandiko rushya", "domain"), "Itumanaho koranabuhanga.")

    def test_the_headword_is_the_main_term_and_keeps_its_id(self) -> None:
        mouse = self.by_head["Imbeba nto"]
        self.assertEqual(mouse["entry_id"], "rcha-it-000002")
        self.assertEqual(mouse["synonym_kin"], "Akabeba (akabêba).")
        self.assertEqual(mouse["pronunciation_kin"], "imbêba ntô")

    def test_new_entries_get_the_next_numbers_in_the_order_of_the_book(self) -> None:
        ids = {r["headword_kin"]: r["entry_id"] for r in self.records}
        self.assertEqual(ids["Urwandiko rushya"], "rcha-it-000006")
        self.assertEqual(ids["Bande"], "rcha-it-000007")
        self.assertEqual(ids["Bayiti"], "rcha-it-000008")
        self.assertEqual([r["entry_id"] for r in self.records], sorted(ids.values()))

    def test_a_domain_without_its_label(self) -> None:
        self.assertEqual(self.field("Bayiti", "french_terms"), ["Octet"])
        self.assertEqual(self.field("Bayiti", "domain"), "Ikoranabuhanga rya mudasobwa.")
        self.assertEqual(self.field("Bayiti"), "Ingano.")

    def test_an_entry_without_a_headword_is_on_the_short_list(self) -> None:
        self.assertEqual(self.short, [{"source_page": 6, "english": "Proxy", "reason": "no headword"}])

    def test_the_changes_name_the_old_and_new_headword(self) -> None:
        changed, new = changes(self.records, registry())
        mouse = next(c for c in changed if c["entry_id"] == "rcha-it-000002")
        self.assertEqual(mouse["headword_kin"], {"old": "Akabeba", "new": "Imbeba nto"})
        self.assertEqual(len(new), 3)

    def test_a_second_run_changes_nothing(self) -> None:
        records, _ = parse(BOOK, self.records)
        self.assertEqual(records, self.records)


class RegistryTest(unittest.TestCase):
    def test_an_entry_of_the_registry_that_is_not_found_stops_the_parse(self) -> None:
        old = registry()
        old[1] = {**old[1], "definition_kin": "Ikindi."}
        with self.assertRaisesRegex(ParseError, "rcha-it-000002 \\(Akabeba\\) is not found"):
            parse(BOOK, old)

    def test_two_equal_definitions_are_told_apart_by_the_English_terms(self) -> None:
        twice = BOOK.replace("Bikorwa na mudasobwa.", "Bikorwa na mudasobwa. Ihuza (ihuûza). Eng: Join. " + LABELS + " Ubundi buryo.")
        twice = twice.replace("guhuza ibintu bibiri.", "guhuza ibintu bibiri. Ihuza (ihuûza). Eng: Joint. " + LABELS + " Ubundi buryo.")
        old = [*registry(), {"entry_id": "rcha-it-000009", "headword_kin": "Ihuza", "english_terms": ["Joint"], "definition_kin": "Ubundi buryo.", "source_page": 5}]
        records, _ = parse(twice, old)
        joint = next(r for r in records if r["english_terms"] == ["Joint"])
        self.assertEqual(joint["entry_id"], "rcha-it-000009")


class VerifyTest(unittest.TestCase):
    def test_the_entries_agree_with_the_book(self) -> None:
        records, short = parse(BOOK, registry())
        self.assertEqual(verify(body_of(BOOK), records, registry(), short), [])

    def test_an_entry_that_is_missing_and_an_id_that_moved(self) -> None:
        records, short = parse(BOOK, registry())
        moved = [{**records[0], "definition_kin": records[1]["definition_kin"]}, *records[2:]]
        found = verify(body_of(BOOK), moved, registry(), short)
        self.assertIn("the book has 9 entries; the data 7, the short list 1", found)
        self.assertIn("rcha-it-000001: definition_kin differs from the old file", found)
        self.assertIn("rcha-it-000002: definition_kin differs from the old file", found)


if __name__ == "__main__":
    unittest.main()
