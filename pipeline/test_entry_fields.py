"""Tests of the fields of one entry, on invented text.

Run from the repository root: python3 -I -m unittest discover -s pipeline
"""

from __future__ import annotations

import unittest

from entry_fields import domain_names, join_synonyms, names, read_fields, without_fill_dashes

DOMAINS = frozenset({"Ikoranabuhanga rya mudasobwa."})
TAIL = "Eng: Tree. Fr: Arbre. NK: Ikoranabuhanga rya mudasobwa. SH: Igiti."


class NamesTest(unittest.TestCase):
    def test_a_name_and_its_pronunciation(self) -> None:
        self.assertEqual(names("Igiti (igitî). "), [("Igiti", "igitî")])

    def test_two_names_without_HI(self) -> None:
        self.assertEqual(names("Igiti (igitî). Urubaho (urubaho). "), [("Igiti", "igitî"), ("Urubaho", "urubaho")])

    def test_brackets_inside_a_word(self) -> None:
        self.assertEqual(names("Kubika mu(ri) (kubîika mu(rî)). "), [("Kubika mu(ri)", "kubîika mu(rî)")])

    def test_a_bracket_too_many(self) -> None:
        self.assertEqual(names("Imbarabice ((imbârabîce). "), [("Imbarabice", "imbârabîce")])

    def test_a_pronunciation_without_its_closing_bracket(self) -> None:
        self.assertEqual(names("Umuryango (umuryaango (W3C). "), [("Umuryango", "umuryaango (W3C)")])

    def test_a_pronunciation_without_its_opening_bracket(self) -> None:
        self.assertEqual(names("Intemberezi inteemberezi). "), [("Intemberezi", "inteemberezi")])

    def test_dashes_before_the_brackets_are_part_of_the_name(self) -> None:
        self.assertEqual(names("Ibiro—koranabuhanga--(ibiro kôranabûhaânga). "), [("Ibiro—koranabuhanga--", "ibiro kôranabûhaânga")])


class FieldsTest(unittest.TestCase):
    def test_all_fields(self) -> None:
        f = read_fields(f"Igiti (igitî). HI: Urubaho (urubaho). {TAIL} ", DOMAINS)
        self.assertEqual((f.headword, f.pronunciation, f.synonym), ("Igiti", "igitî", "Urubaho (urubaho)."))
        self.assertEqual((f.english_terms, f.french_terms, f.domain), (["Tree"], ["Arbre"], "Ikoranabuhanga rya mudasobwa."))
        self.assertEqual(f.problem, "")

    def test_two_synonym_labels_are_joined(self) -> None:
        f = read_fields(f"Igiti (igitî). HI: Urubaho (urubaho). HI: Ibiti (ibitî); ishyamba (ishyaamba). {TAIL}", DOMAINS)
        self.assertEqual(f.synonym, "Urubaho (urubaho); Ibiti (ibitî); ishyamba (ishyaamba).")

    def test_a_synonym_without_HI(self) -> None:
        f = read_fields(f"Igiti (igitî). Urubaho (urubaho). {TAIL}", DOMAINS)
        self.assertEqual((f.headword, f.synonym), ("Igiti", "Urubaho (urubaho)."))

    def test_English_terms_without_a_label(self) -> None:
        f = read_fields("Igiti (igitî) Tree; bush. Fr: Arbre. NK: Ikoranabuhanga rya mudasobwa. SH: Igiti.", DOMAINS)
        self.assertEqual((f.headword, f.english_terms), ("Igiti", ["Tree", "bush"]))

    def test_a_definition_without_its_label(self) -> None:
        text = "Igiti (igitî). Eng: Tree. Fr: Arbre. NK: Ikoranabuhanga rya mudasobwa. Igiti kinini."
        f = read_fields(text, DOMAINS)
        self.assertEqual((f.domain, text[f.definition_start :]), ("Ikoranabuhanga rya mudasobwa.", "Igiti kinini."))

    def test_a_second_domain_is_not_kept(self) -> None:
        f = read_fields("Igiti (igitî). Eng: Tree. Fr: Arbre. NK: Ikoranabuhanga rya mudasobwa. NK: Ikindi. SH: Igiti.", DOMAINS)
        self.assertEqual(f.domain, "Ikoranabuhanga rya mudasobwa.")
        self.assertIn("a second domain, not kept: Ikindi.", f.notes)

    def test_the_headword_has_no_fill_dashes(self) -> None:
        f = read_fields(f"Ibiro—koranabuhanga--(ibiro kôranabûhaânga). {TAIL}", DOMAINS)
        self.assertEqual((f.headword, f.pronunciation), ("Ibiro koranabuhanga", "ibiro kôranabûhaânga"))

    def test_an_entry_without_a_headword(self) -> None:
        self.assertEqual(read_fields(TAIL, DOMAINS).problem, "no headword")

    def test_an_entry_without_a_domain(self) -> None:
        self.assertEqual(read_fields("Igiti (igitî). Eng: Tree. Fr: Arbre. SH: Igiti.", DOMAINS).problem, "no domain")


class HelpersTest(unittest.TestCase):
    def test_domain_names(self) -> None:
        self.assertEqual(domain_names("NK: Isakazamakuru. SH: x NK: Ubwenge buhangano. SH:"), {"Isakazamakuru.", "Ubwenge buhangano."})

    def test_without_fill_dashes(self) -> None:
        self.assertEqual(without_fill_dashes("Ihuzamiraba---mbonezamunyaruko------"), "Ihuzamiraba mbonezamunyaruko")
        self.assertEqual(without_fill_dashes("Ihuzamiyoboro---y’itumanaho"), "Ihuzamiyoboro y’itumanaho")
        self.assertEqual(without_fill_dashes("Ururimi----nyubakankoranabuhanga----"), "Ururimi nyubakankoranabuhanga")

    def test_a_hyphen_or_a_lone_dash_stays(self) -> None:
        for text in ("E-imeli", "Wi-Fi", "Igiti — urubaho", "Igiti -- urubaho", "--Igiti"):
            self.assertEqual(without_fill_dashes(text), text)

    def test_join_synonyms(self) -> None:
        self.assertEqual(join_synonyms(["A (a).", "B (b)."]), "A (a); B (b).")
        self.assertEqual(join_synonyms([]), "")


if __name__ == "__main__":
    unittest.main()
