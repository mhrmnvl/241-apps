#!/usr/bin/env python3
import importlib.util
import unittest
from pathlib import Path

PATH = Path(__file__).with_name("check-wording.py")
SPEC = importlib.util.spec_from_file_location("check_wording", PATH)
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)


class WordingTest(unittest.TestCase):
    def test_the_old_word_is_found_in_every_form(self):
        text = "label: 'Santri'\nlabel: 'Siswa'\n'SANTRI dan santriwati'"
        self.assertEqual(
            check.problems_in(text),
            [(1, "Santri", "siswa"), (3, "SANTRI", "siswa"), (3, "santriwati", "siswa")],
        )

    def test_names_stay(self):
        self.assertEqual(check.problems_in("'BK & Kesantrian', 'Daurah Santri'"), [])

    def test_the_repository_uses_one_word(self):
        self.assertEqual(check.main(), 0)


if __name__ == "__main__":
    unittest.main()
