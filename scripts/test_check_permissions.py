import importlib.util
import json
import pathlib
import tempfile
import unittest


SCRIPT_PATH = pathlib.Path(__file__).with_name("check-permissions.py")
LISTS = "services/academic-service/src/modules/reference_data/simple_lists/kind.rs"


def load_module():
    spec = importlib.util.spec_from_file_location("check_permissions", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class PermissionsTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = pathlib.Path(self.tmp.name)
        codes = ["users.read", *(f"travel-times.{action}" for action in self.mod.LIST_ACTIONS)]
        self.write(self.mod.CATALOG, json.dumps([{"code": code} for code in codes]))
        self.write(LISTS, '    TravelTime => ("travel_times", "travel-times", "Travel time", "Travel times"),\n')
        self.write("services/identity-service/src/users.rs", 'assert_permissions(&user, &["users.read"])?;')
        self.write("apps/admin-web/src/menu.ts", "requiredPermission: 'users.read',")

    def write(self, rel: str, content: str) -> None:
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def test_the_repository_passes(self):
        self.assertEqual(self.mod.check(SCRIPT_PATH.resolve().parent.parent), [])

    def test_used_codes_and_reference_lists_pass(self):
        self.assertEqual(self.mod.check(self.root), [])

    def test_a_code_that_no_service_checks_is_named(self):
        self.write("services/identity-service/src/users.rs", "")
        self.assertEqual(self.mod.check(self.root), ["users.read: no service checks this permission"])

    def test_an_unknown_code_in_the_web_is_named(self):
        for text in ("can('user.read')", "requiredPermission: 'users.edit'", "const code = 'users.edit'"):
            self.write("apps/admin-web/src/menu.ts", text)
            errors = self.mod.check(self.root)
            self.assertEqual(len(errors), 1, text)
            self.assertIn("apps/admin-web/src/menu.ts", errors[0])

    def test_an_audit_action_is_a_permission_resource_and_a_verb(self):
        path = "services/identity-service/src/lock.rs"
        for name in ("users.lock", "users.reset-passwords", "student-parents.delete"):
            self.write(path, f'audit(&client, None, "{name}", None, None).await;')
            self.assertEqual(self.mod.check(self.root), [], name)
        for name in ("accounts.lock", "users.locked", "user.account.lock", "users.reset_passwords"):
            self.write(path, f'audit(&client, None, "{name}", None, None).await;')
            errors = self.mod.check(self.root)
            self.assertEqual(len(errors), 1, name)
            self.assertIn(f"{path}: audit action '{name}'", errors[0])

    def test_specs_and_file_names_are_left_alone(self):
        self.write("apps/admin-web/src/menu.spec.ts", "can('user.read')")
        self.write("apps/admin-web/src/export.ts", "download('students.xlsx')")
        self.assertEqual(self.mod.check(self.root), [])


if __name__ == "__main__":
    unittest.main()
