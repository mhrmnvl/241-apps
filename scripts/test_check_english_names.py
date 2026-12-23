import contextlib
import importlib.util
import io
import json
import pathlib
import tempfile
import unittest


SCRIPT_PATH = pathlib.Path(__file__).with_name("check-english-names.py")


def load_module():
    spec = importlib.util.spec_from_file_location("check_english_names", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class CheckEnglishNamesTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)
        self.baseline()

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, rel, content):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content + "\n", encoding="utf-8")

    def baseline(self, allow=None, frozen=None):
        self.write(
            "scripts/english-names-baseline.json",
            json.dumps({"allow": allow or {}, "frozen": frozen or {}}),
        )

    def run_check(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = self.mod.main([], self.root)
        return code, output.getvalue()

    def assert_refused(self, rel, content, name):
        self.write(rel, content)
        code, output = self.run_check()
        self.assertEqual(code, 1, output)
        self.assertIn(rel, output)
        self.assertIn(name, output)

    def test_refuses_a_rust_name(self):
        self.assert_refused(
            "services/a-service/src/one.rs", "let jumlah_siswa = 1;", "jumlah_siswa"
        )

    def test_refuses_a_name_in_a_vue_script(self):
        self.assert_refused(
            "apps/a-web/src/One.vue",
            "<script setup lang=\"ts\">\nconst daftarKelas = []\n</script>\n<template><p /></template>",
            "daftarKelas",
        )

    def test_refuses_a_name_inside_a_template_string(self):
        self.assert_refused(
            "packages/a/src/one.ts", "const label = `Kelas ${namaKelas}`", "namaKelas"
        )

    def test_refuses_a_name_after_a_lifetime(self):
        self.assert_refused(
            "crates/a/src/one.rs",
            "fn read<'a>(value: &'a str) { let nilai = value; }",
            "nilai",
        )

    def test_refuses_a_file_or_folder_name(self):
        self.assert_refused("apps/a-web/src/rapor/one.ts", "const a = 1", "rapor")

    def test_accepts_indonesian_text(self):
        self.write(
            "apps/a-web/src/One.vue",
            "<script setup lang=\"ts\">\nconst title = 'Daftar siswa'\nconst rule = /^nilai \\d+$/\n"
            "</script>\n<template><p>Daftar kelas</p></template>",
        )
        self.write(
            "services/a-service/src/one.rs",
            'const TITLE: &str = "Daftar siswa"; const RAW: &str = r#"nilai "rapor""#;',
        )
        self.assertEqual(self.run_check()[0], 0)

    def test_accepts_an_allowed_name_only_in_its_area(self):
        self.baseline(allow={"apps/a-web": ["Kelas"]})
        self.write("apps/a-web/src/one.ts", "const row = { Kelas: 'VII-A' }")
        self.assertEqual(self.run_check()[0], 0)
        self.assert_refused(
            "apps/b-web/src/one.ts", "const row = { Kelas: 'VII-A' }", "Kelas"
        )

    def test_a_frozen_area_may_shrink_but_not_grow(self):
        self.baseline(frozen={"apps/a-web": 2})
        self.write("apps/a-web/src/one.ts", "const nilai = 1\nconst rapor = 2")
        self.assertEqual(self.run_check()[0], 0)
        self.write("apps/a-web/src/two.ts", "const legger = 3")
        code, output = self.run_check()
        self.assertEqual(code, 1)
        self.assertIn("3", output)

    def test_skips_generated_and_built_files(self):
        self.write("packages/a-api/src/generated.ts", "const nilai = 1")
        self.write("apps/a-web/dist/one.js", "const nilai = 1")
        self.write("apps/a-web/node_modules/x/one.js", "const nilai = 1")
        self.assertEqual(self.run_check()[0], 0)


if __name__ == "__main__":
    unittest.main()
