"""Tests of check_definitions.py: invented faults, and the committed data.

Run from the repository root: python3 -I -m unittest discover -s pipeline
"""

from __future__ import annotations

import unittest
from typing import Any

import check_definitions
from check_definitions import problems

KNOWN = [{"entry_id": "rcha-it-000002", "ends_with": "umuziki,…", "book": "invented"}]


def entries(*definitions: str) -> list[dict[str, Any]]:
    return [
        {"entry_id": f"rcha-it-{i:06d}", "definition_kin": d}
        for i, d in enumerate(definitions, start=1)
    ]


GOOD = ("Igikoresho kibika amakuru.", "Ubutumwa mu magambo, umuziki,…")


class CheckTest(unittest.TestCase):
    def test_good_definitions_pass(self) -> None:
        texts = (*GOOD, "Amakuru (labels) ya porogaramu z’ubwenge bw’ubukorano (AI).")
        self.assertEqual(problems(entries(*texts), KNOWN), [])

    def test_a_label_in_a_definition(self) -> None:
        found = problems(entries("Igikoresho. Bande. NK Ikoranabuhanga.", GOOD[1]), KNOWN)
        self.assertEqual(found, ["rcha-it-000001: the label 'NK' is in the definition"])

    def test_the_headword_of_the_next_entry_at_the_end(self) -> None:
        for tail in (
            "Amaguru ya kamera (amaguru ya kamera)",
            "Ibanga (ibaanga ry’âmakurû).",
            "Kubika mu(ri) (kubîika mu(rî)).",
            "Urubuga 2.0 (urubûga 2.0).",
            "Intemberezi inteemberezi).",
        ):
            with self.subTest(tail=tail):
                found = problems(entries(f"Igikoresho kibika amakuru. {tail}", GOOD[1]), KNOWN)
                self.assertEqual(len(found), 2 if not tail.endswith(".") else 1, found)
                self.assertIn("a headword and its pronunciation", found[0])

    def test_a_headword_and_English_terms_inside(self) -> None:
        text = "Igikoresho. Umuzindaro (umuziindaaro) Loud speaker; multimedia speaker."
        found = problems(entries(text, GOOD[1]), KNOWN)
        self.assertEqual(len(found), 1)

    def test_a_closing_bracket_of_the_book_is_not_a_pronunciation(self) -> None:
        self.assertEqual(problems(entries("Disiki nka sede, dividi).", GOOD[1]), KNOWN), [])

    def test_a_new_definition_without_a_full_stop(self) -> None:
        found = problems(entries("Igikoresho kibika", GOOD[1]), KNOWN)
        self.assertEqual(found, ["rcha-it-000001: no full stop at the end, and not in the known list"])

    def test_a_known_definition_that_changed(self) -> None:
        found = problems(entries(GOOD[0], "Ubutumwa mu magambo, umuziki"), KNOWN)
        self.assertEqual(found, ["rcha-it-000002: the definition does not end with 'umuziki,…'"])
        found = problems(entries(GOOD[0], "Ubutumwa mu magambo."), KNOWN)
        self.assertEqual(
            found, ["rcha-it-000002: in the known list, but its definition ends with a full stop"]
        )

    def test_an_empty_definition(self) -> None:
        found = problems(entries("", GOOD[1]), KNOWN)
        self.assertEqual(found, ["rcha-it-000001: the definition is empty"])

    def test_the_committed_data_passes(self) -> None:
        self.assertEqual(check_definitions.main([]), 0)


if __name__ == "__main__":
    unittest.main()
