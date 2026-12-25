import importlib.util
import pathlib
import tempfile
import unittest


SCRIPT_PATH = pathlib.Path(__file__).with_name("check-service-graph.py")


def load_module():
    spec = importlib.util.spec_from_file_location("check_service_graph", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class ServiceGraphTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)
        for name in ("identity", "presence", "academic", "student", "assessment", "employee"):
            self.write(name, "main.rs", "fn main() {}\n")
        self.write("academic", "student.rs", "use service_clients::student::StudentClient;\n")
        self.write("academic", "employee.rs", "use service_clients::employee::EmployeeClient;\n")
        self.write("student", "academic.rs", "use service_clients::academic::AcademicClient;\n")
        self.write("student", "scores.rs", "use service_clients::assessment::AssessmentClient;\n")
        self.write("assessment", "student.rs", "use service_clients::student::StudentClient;\n")

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, service: str, rel: str, content: str) -> None:
        path = self.root / f"services/{service}-service/src" / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def test_the_repository_has_no_new_cycle(self):
        self.assertEqual(self.mod.check(SCRIPT_PATH.resolve().parent.parent), [])

    def test_the_two_known_edges_pass(self):
        self.assertEqual(self.mod.check(self.root), [])

    def test_identity_may_call_no_service(self):
        self.write("identity", "student.rs", "use service_clients::student::StudentClient;\n")
        errors = self.mod.check(self.root)
        self.assertEqual(len(errors), 1)
        self.assertIn("identity", errors[0])
        self.assertIn("student", errors[0])

    def test_presence_may_call_academic(self):
        self.write("presence", "academic.rs", "use service_clients::academic::AcademicClient;\n")
        self.assertEqual(self.mod.check(self.root), [])

    def test_payroll_calls_do_not_count_for_employee(self):
        self.write("employee", "academic.rs", "use service_clients::academic::AcademicClient;\n")
        self.write("employee", "presence.rs", "use service_clients::presence::PresenceClient;\n")
        self.assertEqual(self.mod.check(self.root), [])

    def test_an_address_in_the_configuration_counts_as_a_call(self):
        self.write("employee", "config.rs", 'const URL: &str = "STUDENT_SERVICE_URL";\n')
        self.write("student", "academic.rs", "fn none() {}\n")
        self.write("student", "config.rs", 'const URL: &str = "EMPLOYEE_SERVICE_URL";\n')
        errors = self.mod.check(self.root)
        self.assertEqual(errors, ["services call each other in a circle: employee -> student -> employee"])

    def test_a_longer_cycle_is_printed_whole(self):
        self.write("presence", "academic.rs", "use service_clients::academic::AcademicClient;\n")
        self.write("employee", "student.rs", "use service_clients::student::StudentClient;\n")
        errors = self.mod.check(self.root)
        self.assertEqual(
            errors, ["services call each other in a circle: academic -> employee -> student -> academic"]
        )

    def test_a_known_edge_that_is_gone_must_leave_the_list(self):
        self.write("student", "scores.rs", "fn none() {}\n")
        errors = self.mod.check(self.root)
        self.assertEqual(len(errors), 1)
        self.assertIn("student -> assessment", errors[0])


if __name__ == "__main__":
    unittest.main()
