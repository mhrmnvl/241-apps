import importlib.util
import json
import pathlib
import tempfile
import unittest


SCRIPT_PATH = pathlib.Path(__file__).with_name("check-error-codes.py")


def load_module():
    spec = importlib.util.spec_from_file_location("check_error_codes", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class ErrorCodesTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)
        self.catalog("platform", {})

    def tearDown(self):
        self.tmp.cleanup()

    def catalog(self, name: str, sentences: dict[str, str]):
        path = self.root / "packages/web-shared/src/errors" / f"{name}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(sentences), encoding="utf-8")

    def rust(self, service: str, body: str, file: str = "src/rules.rs"):
        path = self.root / "services" / f"{service}-service" / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body, encoding="utf-8")

    def core(self, body: str, crate: str = "platform-core"):
        path = self.root / "crates" / crate / "src/core.rs"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body, encoding="utf-8")

    def errors(self) -> list[str]:
        return load_module().check_workspace(self.root)

    def assert_one(self, *parts: str):
        errors = self.errors()
        self.assertEqual(len(errors), 1, errors)
        for part in parts:
            self.assertIn(part, errors[0])

    def test_refuses_one_code_with_two_statuses(self):
        self.catalog("platform", {"CLASS_FULL": "Kelas penuh."})
        self.rust("a", 'fn f() { AppError::conflict("CLASS_FULL") }')
        self.rust("b", 'fn f() { AppError::bad_request("CLASS_FULL") }')
        self.assert_one("CLASS_FULL has more than one status", "a-service", "b-service")

    def test_accepts_not_found_next_to_one_other_status(self):
        self.catalog("a", {"CLASS_NOT_FOUND": "Kelas tidak ditemukan."})
        self.rust(
            "a",
            'fn f() { AppError::not_found("CLASS_NOT_FOUND") }\n'
            'fn g() { AppError::bad_request("CLASS_NOT_FOUND") }\n',
        )
        self.assertEqual(self.errors(), [])

    def test_accepts_a_code_with_its_sentence_and_values(self):
        self.catalog("a", {"CLASS_FULL": "Kelas {name} penuh ({capacity:number} siswa)."})
        self.rust(
            "a",
            'fn f() {\n    AppError::conflict("CLASS_FULL")\n'
            '        .with("name", format!("{} \\"(x)\\"", class.name(1)))\n'
            '        .with("capacity", 32)\n}\n',
        )
        self.assertEqual(self.errors(), [])

    def test_rejects_a_text_in_place_of_a_code(self):
        self.rust("a", 'fn f() {\n    AppError::bad_request("Kelas penuh");\n}\n')
        self.assert_one("services/a-service/src/rules.rs:2", "Kelas penuh", "SCREAMING_SNAKE_CASE")

    def test_rejects_a_code_without_a_sentence(self):
        self.catalog("b", {"CLASS_FULL": "Kelas penuh."})
        self.rust("a", 'fn f() { Refusal::new("CLASS_FULL"); }\n')
        self.rust("b", 'fn f() { Refusal::new("CLASS_FULL"); }\n')
        self.assert_one("services/a-service/src/rules.rs:1", "CLASS_FULL", "errors/a.json")

    def test_follows_a_code_that_is_a_constant(self):
        self.rust(
            "a",
            'const FULL: &str = "CLASS_FULL";\nfn f() {\n    AppError::conflict(\n        FULL,\n    );\n}\n',
        )
        self.assert_one("services/a-service/src/rules.rs:3", "CLASS_FULL")

    def test_allows_sign_in_and_server_failure_codes_without_a_sentence(self):
        self.rust(
            "a",
            'fn f() { AppError::unauthorized("SESSION_ENDED"); }\n'
            'fn g() { AppError::service_unavailable("UPSTREAM_FAILED"); }\n'
            'fn h() { Refusal::new("INTERNAL_SERVER_ERROR"); }\n',
        )
        self.assertEqual(self.errors(), [])

    def test_checks_the_shared_crate_against_the_platform_catalog(self):
        self.core('fn f() { AppError::bad_request("EMPTY_FILE"); }\n')
        self.assert_one("crates/platform-core/src/core.rs:1", "EMPTY_FILE", "errors/platform.json")
        self.catalog("platform", {"EMPTY_FILE": "Pilih berkas."})
        self.assertEqual(self.errors(), [])

    def test_checks_every_shared_crate_and_the_code_a_client_refuses_with(self):
        self.core("fn f() {}\n")
        self.core('const CODES: Codes = Codes {\n    refused: "NIS_TAKEN",\n};\n', "clients")
        self.assert_one("crates/clients/src/core.rs:2", "NIS_TAKEN", "errors/platform.json")
        self.catalog("platform", {"NIS_TAKEN": "NIS sudah dipakai."})
        self.assertEqual(self.errors(), [])

    def test_rejects_a_sentence_whose_value_is_not_given(self):
        self.catalog("a", {"CLASS_FULL": "Kelas {name} penuh ({capacity} siswa)."})
        self.rust("a", 'fn f() { AppError::conflict("CLASS_FULL").with("name", n); }\n')
        self.assert_one("services/a-service/src/rules.rs:1", "CLASS_FULL", "capacity")

    def test_rejects_a_list_without_the_sentence_of_its_items(self):
        self.catalog("a", {"SEATS_SHORT": "Kursi kurang. {classes:item}"})
        self.rust("a", 'fn f() { AppError::conflict("SEATS_SHORT").with("classes", c); }\n')
        self.assert_one("SEATS_SHORT", "item.classes")

    def test_rejects_a_sentence_that_nobody_raises(self):
        self.catalog("a", {"CLASS_FULL": "Kelas penuh.", "field.name": "Nama"})
        self.rust("a", "fn f(c: char) -> bool { c == '\"' }\nfn g() { let _ = \"x\"; }\n")
        self.rust("b", 'fn f() { AppError::unauthorized("CLASS_FULL"); }\n')
        self.assert_one("errors/a.json", "CLASS_FULL")

    def test_rejects_one_code_in_two_catalogs(self):
        self.catalog("a", {"CLASS_FULL": "Kelas penuh."})
        self.catalog("b", {"CLASS_FULL": "Kelas sudah penuh."})
        for service in ("a", "b"):
            self.rust(service, 'fn f() { Refusal::new("CLASS_FULL"); }\n')
        self.assert_one("CLASS_FULL", "a.json", "b.json")

    def test_ignores_test_code(self):
        self.rust("a", '#[cfg(test)]\nmod tests {\n    fn f() { Refusal::new("missing"); }\n}\n')
        self.rust("a", 'fn f() { Refusal::new("missing"); }\n', "tests/rules.rs")
        self.assertEqual(self.errors(), [])


if __name__ == "__main__":
    unittest.main()
