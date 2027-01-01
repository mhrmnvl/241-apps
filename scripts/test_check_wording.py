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
            [
                (1, "Santri", "siswa"),
                (3, "SANTRI", "siswa"),
                (3, "santriwati", "siswa"),
            ],
        )

    def test_the_admission_has_one_name(self):
        self.assertEqual(
            check.problems_in("title: 'Admin PSB'\nnumber: 'PSB-2026-001'"),
            [(1, "PSB", "PPDB")],
        )

    def test_names_stay(self):
        self.assertEqual(check.problems_in("'BK & Kesantrian', 'Daurah Santri'"), [])

    def test_one_word_per_action_in_shown_text(self):
        text = "label: 'Edit Data'\n        Reset\n'Tautan reset password salah.'\n<b>Import</b>"
        self.assertEqual(
            check.web_problems_in(text),
            [
                (1, "Edit", "ubah"),
                (2, "Reset", "atur ulang"),
                (3, "reset", "atur ulang"),
                (3, "password", "kata sandi"),
                (4, "Import", "impor"),
            ],
        )

    def test_optional_marker_is_rejected_in_shown_text(self):
        self.assertEqual(
            check.web_problems_in("<Label>Catatan (Opsional)</Label>"),
            [(1, "(Opsional)", "remove optional marker")],
        )

    def test_optional_marker_in_code_is_not_shown_text(self):
        self.assertEqual(
            check.web_problems_in("const optional = schema.optional()"),
            [],
        )

    def test_optional_marker_variants_are_rejected(self):
        text = "label: 'Catatan (boleh kosong)'\nplaceholder: 'Ringkasan (tidak wajib)'"
        self.assertEqual(
            check.web_problems_in(text),
            [
                (1, "(boleh kosong)", "remove optional marker"),
                (2, "(tidak wajib)", "remove optional marker"),
            ],
        )

    def test_code_is_not_shown_text(self):
        text = "\n".join(
            (
                "import Edit from './Edit.vue'",
                "const password = form.password",
                'type="password" autocomplete="new-password"',
                "router.push({ name: 'reset-password' })",
                '<ResetPasswordForm @reset="reset()" />',
                "return api.post('/auth/password/reset', body)",
            )
        )
        self.assertEqual(check.web_problems_in(text), [])

    def test_the_repository_uses_one_word(self):
        self.assertEqual(check.main(), 0)


if __name__ == "__main__":
    unittest.main()
