import contextlib
import importlib.util
import io
import json
import pathlib
import tempfile
import unittest


SCRIPT_PATH = pathlib.Path(__file__).with_name("check-clones.py")
BLOCK = "\n".join(f"export const value{i} = compute({i})" for i in range(12))
OTHER = "\n".join(f"export const other{i} = derive({i})" for i in range(12))


def load_module():
    spec = importlib.util.spec_from_file_location("check_clones", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class CheckClonesTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, rel, content):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content + "\n", encoding="utf-8")

    def baseline(self, web=0, rust=0, allow=()):
        self.write(
            "scripts/clone-baseline.json",
            json.dumps({"web": web, "rust": rust, "allow": list(allow)}),
        )

    def run_check(self, *args):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = self.mod.main([*args], self.root)
        return code, output.getvalue()

    def test_reports_a_block_shared_by_two_apps(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.write("apps/b-web/src/two.vue", BLOCK)
        self.baseline()
        code, output = self.run_check()
        self.assertEqual(code, 1)
        self.assertIn("apps/a-web/src/one.ts", output)
        self.assertIn("apps/b-web/src/two.vue", output)
        self.assertIn("12", output)

    def test_ignores_a_copy_inside_one_app(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.write("apps/a-web/src/two.ts", BLOCK)
        self.baseline()
        self.assertEqual(self.run_check()[0], 0)

    def test_ignores_specs_generated_clients_and_type_files(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.write("apps/b-web/src/one.spec.ts", BLOCK)
        self.write("apps/b-web/src/one.d.ts", BLOCK)
        self.write("packages/b-api/src/one.ts", BLOCK)
        self.write("apps/b-web/node_modules/x/one.ts", BLOCK)
        self.baseline()
        self.assertEqual(self.run_check()[0], 0)

    def test_ignores_an_allowed_pair_but_not_a_third_copy(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.write("apps/b-web/src/two.ts", BLOCK)
        allow = [
            {
                "files": ["apps/a-web/src/one.ts", "apps/b-web/src/two.ts"],
                "reason": "differs on purpose",
            }
        ]
        self.baseline(allow=allow)
        self.assertEqual(self.run_check()[0], 0)
        self.write("apps/c-web/src/three.ts", BLOCK)
        code, output = self.run_check()
        self.assertEqual(code, 1)
        self.assertIn("apps/c-web/src/three.ts", output)

    def test_refuses_an_allowance_without_a_reason_or_with_a_missing_file(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.baseline(
            allow=[
                {"files": ["apps/a-web/src/one.ts"], "reason": ""},
                {"files": ["apps/b-web/src/gone.ts"], "reason": "old"},
            ]
        )
        code, output = self.run_check()
        self.assertEqual(code, 1)
        self.assertIn("reason", output)
        self.assertIn("apps/b-web/src/gone.ts", output)

    def test_names_the_cluster_that_raises_the_total(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.write("apps/b-web/src/two.ts", BLOCK)
        self.baseline(web=12)
        self.assertEqual(self.run_check()[0], 0)
        self.write("apps/a-web/src/new.ts", OTHER)
        self.write("packages/ui/src/new.ts", OTHER)
        code, output = self.run_check()
        self.assertEqual(code, 1)
        self.assertIn("packages/ui/src/new.ts", output)

    def test_asks_for_an_update_when_the_total_drops(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.baseline(web=40)
        code, output = self.run_check()
        self.assertEqual(code, 0)
        self.assertIn("--update", output)

    def test_update_writes_the_totals_and_keeps_the_allowances(self):
        self.write("apps/a-web/src/one.ts", BLOCK)
        self.write("apps/b-web/src/two.ts", BLOCK)
        self.write("services/a/src/one.rs", OTHER)
        self.write("crates/b/src/two.rs", OTHER)
        allow = [{"files": ["apps/a-web/src/one.ts"], "reason": "kept"}]
        self.baseline(allow=allow)
        self.assertEqual(self.run_check("--update")[0], 0)
        saved = json.loads(
            (self.root / "scripts/clone-baseline.json").read_text("utf-8")
        )
        self.assertEqual(saved, {"web": 12, "rust": 12, "allow": allow})

    def test_skips_rust_test_modules(self):
        body = f"#[cfg(test)]\nmod tests {{\n{BLOCK}\n}}"
        self.write("services/a/src/one.rs", body)
        self.write("services/b/src/two.rs", body)
        self.baseline()
        self.assertEqual(self.run_check()[0], 0)


if __name__ == "__main__":
    unittest.main()
