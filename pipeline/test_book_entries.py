"""Tests of the start of each entry of the book, on invented text.

Run from the repository root: python3 -I -m unittest discover -s pipeline
"""

from __future__ import annotations

import unittest

from book_entries import book_entries

BEFORE = "Eng: Old. Fr: Vieux. NK: Ikoranabuhanga. SH: Ijambo rya mbere"
AFTER = "Fr: Mot. NK: Ikoranabuhanga. SH: Ijambo rishya."


def next_start(middle: str) -> str:
    """The text from the start of the second entry in `BEFORE middle AFTER`."""
    body = f"{BEFORE}{middle} {AFTER}"
    entries = book_entries(body)
    return body[entries[1].start :]


class EntryStartTest(unittest.TestCase):
    def check(self, middle: str, start: str) -> None:
        self.assertTrue(next_start(middle).startswith(start), next_start(middle))

    def test_after_a_full_stop(self) -> None:
        self.check(". Igiti (igitî). Eng: Tree.", "Igiti (igitî)")

    def test_without_a_full_stop_after_the_pronunciation(self) -> None:
        self.check(". Igiti (igitî) Eng: Tree.", "Igiti (igitî)")

    def test_after_a_definition_that_ends_with_brackets(self) -> None:
        self.check(" ya mudasobwa (CPU). Igice (igicê). Eng: Part.", "Igice (igicê)")

    def test_after_a_definition_without_a_full_stop(self) -> None:
        text = " ikoreshwa na mudasobwa zose zo mu biro by’ikigo Imbika (imbîika). Eng: Store."
        self.check(text, "Imbika (imbîika)")

    def test_a_synonym_without_its_label(self) -> None:
        self.check(". Igiti gito (igitî gitô). Igiti nto (igitî ntô). Eng: Bush.", "Igiti gito")

    def test_synonyms_with_labels(self) -> None:
        self.check(". Igiti (igitî). HI. Urubaho (urubaho). HI: Ibiti (ibitî). Eng: Wood.", "Igiti (igitî)")

    def test_a_faulty_English_label(self) -> None:
        self.check(". Igiti (igitî). EnIg: Tree.", "Igiti (igitî)")

    def test_English_terms_without_a_label(self) -> None:
        self.check(". Umuvugizi (umuvuugiizi) Speaker; small speaker.", "Umuvugizi")
        self.check(". Ihindura (ihiindura) HI: Ihinduka (ihiinduka). Change.", "Ihindura")

    def test_a_note_in_brackets_before_the_headword(self) -> None:
        self.check(". (Ifoto) Leta (leeta). Eng: State.", "Leta (leeta)")

    def test_an_entry_without_a_headword(self) -> None:
        self.check(". Eng: Proxy.", "Eng: Proxy.")


if __name__ == "__main__":
    unittest.main()
