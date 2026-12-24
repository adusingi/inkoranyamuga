"""Tests of check_entries.py: invented faults, and the committed data.

Run from the repository root: python3 -I -m unittest discover -s pipeline
"""

from __future__ import annotations

import unittest
from typing import Any

import check_entries
from check_entries import problems


def entry(n: int, head: str = "Igiti", english: str = "Tree", **more: Any) -> dict[str, Any]:
    base = {
        "entry_id": f"rcha-it-{n:06d}",
        "headword_kin": head,
        "pronunciation_kin": "igitî",
        "synonym_kin": "",
        "english_terms": [english],
        "french_terms": ["Arbre"],
        "domain": "Ikoranabuhanga rya mudasobwa.",
    }
    return {**base, **more}


SHORT = {"book_entries": 3, "entries": [{"source_page": 1, "english": "Proxy", "reason": "no headword"}]}


class ProblemsTest(unittest.TestCase):
    def test_good_entries(self) -> None:
        self.assertEqual(problems([entry(1), entry(2)], SHORT, set()), [])

    def test_the_number_of_entries(self) -> None:
        self.assertEqual(problems([entry(1)], SHORT, set()), ["1 entries; the book has 2 complete entries"])

    def test_an_id_twice_or_missing(self) -> None:
        found = problems([entry(1), entry(1)], SHORT, set())
        self.assertEqual(found, ["rcha-it-000001: entry 2 of the file must have the ID rcha-it-000002"])

    def test_a_label_in_a_field(self) -> None:
        found = problems([entry(1), entry(2, french_terms=["Message. NK. Itumanaho"])], SHORT, set())
        self.assertEqual(found, ["rcha-it-000002: the label 'NK.' is in 'Message. NK. Itumanaho'"])

    def test_a_headword_that_is_a_term(self) -> None:
        found = problems([entry(1), entry(2, head="PowerPoint", english="powerpoint")], SHORT, set())
        self.assertEqual(found, ["rcha-it-000002: the headword 'PowerPoint' is also a term of the entry"])
        self.assertEqual(problems([entry(1), entry(2, head="Java", english="JAVA")], SHORT, {"rcha-it-000002"}), [])

    def test_a_headword_with_fill_dashes(self) -> None:
        for head in ("Igiti--", "Igiti---urubaho", "Igiti—urubaho"):
            found = problems([entry(1), entry(2, head=head)], SHORT, set())
            self.assertEqual(found, [f"rcha-it-000002: the headword {head!r} has fill dashes"])
        self.assertEqual(problems([entry(1), entry(2, head="E-imeli")], SHORT, set()), [])

    def test_a_fill_dash_entry_has_the_words_of_its_pronunciation(self) -> None:
        good = entry(120, head="Ibiro koranabuhanga", pronunciation_kin="ibiro kôranabûhaânga")
        bad = entry(120, head="Ibirokoranabuhanga", pronunciation_kin="ibiro kôranabûhaânga")
        short = {"book_entries": 1, "entries": []}
        self.assertEqual([p for p in problems([good], short, set()) if "pronunciation" in p], [])
        found = [p for p in problems([bad], short, set()) if "pronunciation" in p]
        self.assertEqual(found, ["rcha-it-000120: the headword 'Ibirokoranabuhanga' has not the words of its pronunciation"])

    def test_a_known_entry_that_is_gone(self) -> None:
        self.assertEqual(problems([entry(1), entry(2)], SHORT, {"rcha-it-000009"}), ["rcha-it-000009: in the known list, but not in the data"])


class CommittedDataTest(unittest.TestCase):
    def test_the_committed_data_has_no_problem(self) -> None:
        self.assertEqual(check_entries.main([]), 0)


if __name__ == "__main__":
    unittest.main()
