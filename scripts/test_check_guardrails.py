import importlib.util
import json
import pathlib
import tempfile
import unittest


SCRIPT_PATH = pathlib.Path(__file__).with_name("check-guardrails.py")


def load_module():
    spec = importlib.util.spec_from_file_location("check_guardrails", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class GuardrailsTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, rel: str, content: str) -> pathlib.Path:
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        return path

    def test_rejects_line_block_and_doc_comments(self):
        self.write("services/a/src/line.rs", "pub fn a() {\n    // bad\n}\n")
        self.write("services/a/src/block.rs", "pub fn b() { /* bad */ }\n")
        self.write("services/a/src/doc.rs", "/// doc\npub fn c() {}\n")
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 3)
        self.assertTrue(all("comment" in e.lower() for e in errors))

    def test_every_layer_uses_only_the_layers_below_it(self):
        base = "services/a/src/modules/loans"
        self.write(f"{base}/domain.rs", "use sqlx::Error;\n")
        self.write(f"{base}/domain/rules.rs", "#[derive(sqlx::Type)]\nstruct A;\n")
        self.write(f"{base}/domain/refs.rs", "use super::super::repo::LoanRow;\n")
        self.write(f"{base}/repo/queries.rs", "use crate::modules::loans::use_cases::list::Filter;\n")
        self.write(f"{base}/use_cases/lend.rs", "use axum::http::HeaderMap;\n")
        self.write(f"{base}/use_cases/list.rs", 'fn a() { sqlx::query("SELECT 1"); }\n')
        self.write(f"{base}/http/list.rs", "use sqlx::query_scalar;\nfn a() { query_scalar(X); }\n")
        self.assertEqual(
            self.mod.check_layers(self.root),
            [
                f"{base}/domain/refs.rs: domain must not use repo",
                f"{base}/domain/rules.rs: domain must not use sqlx",
                f"{base}/domain.rs: domain must not use sqlx",
                f"{base}/http/list.rs: http must not use sqlx::query",
                f"{base}/repo/queries.rs: repo must not use use_cases",
                f"{base}/use_cases/lend.rs: use_cases must not use axum",
                f"{base}/use_cases/list.rs: use_cases must not use sqlx::query",
            ],
        )

    def test_a_layer_may_use_the_layers_below_it_and_anything_in_its_tests(self):
        base = "services/a/src/modules/loans"
        self.write(
            f"{base}/domain.rs",
            "use url::Url;\n#[cfg(test)]\nmod tests {\n    use axum::http::StatusCode;\n}\n",
        )
        self.write(f"{base}/repo.rs", "use super::domain::Loan;\nfn a() { sqlx::query(X); }\n")
        self.write(f"{base}/use_cases/lend.rs", "use sqlx::PgPool;\nuse super::super::repo;\n")
        self.write(f"{base}/http.rs", "use axum::Json;\nuse super::use_cases::lend;\n")
        self.write(f"{base}/mod.rs", "use axum::Router;\nmod http;\nmod repo;\n")
        self.assertEqual(self.mod.check_layers(self.root), [])

    def test_rejects_a_second_name_for_the_same_filter(self):
        def contract(path: str, name: str) -> str:
            return json.dumps(
                {"paths": {path: {"get": {"parameters": [{"name": name, "in": "query"}]}}}}
            )

        self.write("contracts/a/openapi.json", contract("/things", "keyword"))
        self.write("contracts/b/openapi.json", contract("/things", "search"))
        self.write("contracts/c/openapi.json", contract("/sso/authorize", "state"))
        self.assertEqual(
            self.mod.check_filter_names(self.root),
            ["a /things: filter keyword must be search"],
        )

    def test_ignores_comment_tokens_inside_string_and_raw_string_literals(self):
        code = (
            'pub fn urls() -> (&\'static str, &\'static str, &\'static str) {\n'
            '    ("https://example.com/a", r#"// not a comment /* nope */"#, "/* ok */")\n'
            '}\n'
        )
        self.write("services/a/src/ok.rs", code)
        self.assertEqual(self.mod.check_workspace(self.root), [])

    def test_rejects_production_file_over_200_non_empty_lines(self):
        lines = ["pub fn f() {"] + ["    let _x = 1;"] * 200 + ["}"]
        self.write("services/a/src/big.rs", "\n".join(lines) + "\n")
        errors = self.mod.check_workspace(self.root)
        self.assertTrue(any("200" in e for e in errors))

    def test_excludes_cfg_test_module_from_200_line_production_budget(self):
        prod = ["pub fn f() -> i32 { 1 }"] * 10
        tests = ["#[cfg(test)]", "mod tests {"] + ["    const X: i32 = 1;"] * 210 + ["}"]
        self.write("services/a/src/with_tests.rs", "\n".join(prod + tests) + "\n")
        self.assertEqual(self.mod.check_workspace(self.root), [])

    def test_allows_super_admin_only_in_service_kit_access_control(self):
        self.write(
            "crates/service-kit/src/access_control.rs",
            'pub fn is_super(role: &str) -> bool { role == "SUPER_ADMIN" }\n',
        )
        self.assertEqual(self.mod.check_workspace(self.root), [])

        self.write(
            "services/library-service/src/bad_auth.rs",
            'pub fn check(role: &str) -> bool { role == "SUPER_ADMIN" }\n',
        )
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 1)
        self.assertIn("role", errors[0].lower())

    def test_rejects_role_name_branching_in_services(self):
        self.write(
            "services/library-service/src/bad_role.rs",
            'pub fn check(roles: &[String]) -> bool { roles.iter().any(|r| r == "LIBRARIAN") }\n',
        )
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 1)
        self.assertIn("role", errors[0].lower())

    def test_rejects_dot_roles_access_for_student_or_employee_outside_service_kit(self):
        self.write(
            "services/library-service/src/policy_domain.rs",
            'pub fn as_db(student: bool) -> &\'static str { if student { "STUDENT" } else { "EMPLOYEE" } }\n',
        )
        self.assertEqual(self.mod.check_workspace(self.root), [])

        self.write(
            "services/library-service/src/bad_student_role.rs",
            'pub fn is_student(user: &User) -> bool { user.roles.iter().any(|r| r == "STUDENT") }\n',
        )
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 1)
        self.assertIn("roles", errors[0].lower())

    def test_rejects_counseling_role_literals_in_services(self):
        for role in (
            "COUNSELOR",
            "STUDENT_AFFAIRS_STAFF",
            "VICE_PRINCIPAL_STUDENT_AFFAIRS",
            "OPERATOR",
        ):
            self.write(
                f"services/counseling-service/src/bad_{role.lower()}.rs",
                f'pub fn check(role: &str) -> bool {{ role == "{role}" }}\n',
            )
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 4)
        self.assertTrue(all("role" in e.lower() for e in errors))

    @staticmethod
    def rust_lines(count: int) -> str:
        return "".join(f"pub fn f{index}() {{}}\n" for index in range(count))

    def test_requires_the_rejection_envelope_in_every_router(self):
        self.write("services/a/src/app.rs", "pub fn build_router() {}\n")
        self.write("services/b/src/app.rs", "fn b() { apply_standard_layers(r) }\n")
        self.write("services/c/src/app.rs", "fn c() { map_response(with_request_log) }\n")
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 1)
        self.assertIn("services/a/src/app.rs", errors[0])

    def test_accepts_test_file_within_limit(self):
        self.write("services/a/tests/small_tests.rs", self.rust_lines(10))
        self.assertEqual(self.mod.check_workspace(self.root, {}), [])

    def test_rejects_unlisted_test_file_over_limit(self):
        self.write(
            "services/a/tests/big_tests.rs",
            self.rust_lines(self.mod.MAX_TEST_LINES + 1),
        )
        errors = self.mod.check_workspace(self.root, {})
        self.assertEqual(len(errors), 1)
        self.assertIn("exceeds limit", errors[0])

    def test_accepts_baselined_test_file_at_frozen_size(self):
        self.write("services/a/tests/legacy_tests.rs", self.rust_lines(900))
        baseline = {"services/a/tests/legacy_tests.rs": 900}
        self.assertEqual(self.mod.check_workspace(self.root, baseline), [])

    def test_rejects_baselined_test_file_that_grew(self):
        self.write("services/a/tests/legacy_tests.rs", self.rust_lines(901))
        baseline = {"services/a/tests/legacy_tests.rs": 900}
        errors = self.mod.check_workspace(self.root, baseline)
        self.assertEqual(len(errors), 1)
        self.assertIn("frozen baseline 900", errors[0])

    def test_baseline_file_matches_repository_state(self):
        repo_root = SCRIPT_PATH.resolve().parent.parent
        baseline = self.mod.load_test_size_baseline()
        self.assertTrue(baseline)
        for rel, frozen in baseline.items():
            target = repo_root / rel
            self.assertTrue(target.exists(), f"baselined file missing: {rel}")
            actual = self.mod.count_nonempty_lines(
                target.read_text(encoding="utf-8")
            )
            self.assertLessEqual(actual, frozen, f"{rel} grew beyond baseline")

    def test_rejects_a_service_that_calls_another_service_itself(self):
        self.write(
            "services/a/src/clients/students.rs",
            'pub async fn all(c: &ServiceClient) { c.get_data(BASE, "/students").await; }\n',
        )
        self.write(
            "services/a/src/clients/raw.rs",
            'pub fn raw(c: &ServiceClient) { c.request(Method::GET, BASE, "/students"); }\n',
        )
        self.write(
            "services/a/src/main.rs",
            "fn main() { StudentClient::new(ServiceClient::new(http, token, limit), url); }\n",
        )
        self.write(
            "services/a/src/gateway.rs",
            "pub fn page(&self) { self.http.request(Method::GET, url); }\n",
        )
        self.write(
            "crates/service-clients/src/provider.rs",
            'pub async fn all(c: &ServiceClient) { c.get_data(BASE, "/students").await; }\n',
        )
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 2)
        self.assertTrue(all("crates/service-clients" in e for e in errors))

    def test_rejects_a_file_name_that_has_another_form_elsewhere(self):
        for rel in (
            "services/a/src/modules/x/dtos.rs",
            "services/a/src/modules/x/dtos/list.rs",
            "services/a/src/modules/x/http_dtos.rs",
            "services/a/src/modules/x/use_cases/create_uc.rs",
            "services/a/src/platform/students.rs",
            "services/a/tests/routes.rs",
        ):
            self.write(rel, "fn f() {}\n")
        for rel in (
            "services/a/src/modules/x/dto.rs",
            "services/a/src/clients/students.rs",
            "services/a/tests/routes_tests.rs",
            "services/a/tests/common/mod.rs",
        ):
            self.write(rel, "fn f() {}\n")
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 6, errors)

    def test_a_handler_starts_with_handle(self):
        path = '#[utoipa::path(\n    get,\n    path = "/a/{id}",\n)]\n'
        self.write("services/a/src/modules/x/http.rs", path + "pub(crate) async fn list() {}\n")
        self.write("services/a/src/modules/y/http.rs", path + "pub(super) async fn handle_list() {}\n")
        errors = self.mod.check_workspace(self.root)
        self.assertEqual(len(errors), 1)
        self.assertIn("list", errors[0])

    def test_a_new_request_body_ends_in_request(self):
        def body(name, kind="application/json"):
            return {"post": {"requestBody": {"content": {kind: {"schema": {"$ref": f"#/components/schemas/{name}"}}}}}}

        paths = {
            "/a": body("CreateAInput"),
            "/b": body("CreateBInput"),
            "/c": body("CreateCRequest"),
            "/d": body("PhotoForm", "multipart/form-data"),
        }
        self.write("contracts/a/openapi.json", json.dumps({"paths": paths}))
        errors = self.mod.check_request_names(self.root, {"a": ["CreateAInput"]})
        self.assertEqual(len(errors), 1, errors)
        self.assertIn("CreateBInput", errors[0])
        errors = self.mod.check_request_names(self.root, {"a": ["CreateAInput", "CreateBInput", "Gone"]})
        self.assertEqual(len(errors), 1, errors)
        self.assertIn("Gone", errors[0])

    def write_sql(self, module: str, sql: str) -> None:
        self.write(
            f"services/student-service/src/modules/{module}/repo.rs",
            f'fn save() {{ sqlx::query("{sql}") }}\n',
        )

    def test_a_table_has_one_module_that_writes_it(self):
        self.write_sql("parents", "INSERT INTO parents (name) VALUES ($1)")
        self.assertEqual(self.mod.check_table_writers(self.root, {}), [])

        self.write_sql("students", "UPDATE parents SET name = $1 WHERE id = $2")
        errors = self.mod.check_table_writers(self.root, {})
        self.assertEqual(
            errors, ["student-service/parents is written by parents, students: use one module"]
        )

    def test_a_second_writer_needs_an_owner_and_a_reason(self):
        self.write_sql("parents", "INSERT INTO parents (name) VALUES ($1)")
        self.write_sql("students", "UPDATE parents SET name = $1")
        listed = {"owner": "parents", "also": {"students": "keeps the name of the applicant"}}
        writers = {"student-service/parents": listed}
        self.assertEqual(self.mod.check_table_writers(self.root, writers), [])

        self.write_sql("imports", "INSERT INTO parents (name) VALUES ($1)")
        errors = self.mod.check_table_writers(self.root, writers)
        self.assertEqual(
            errors, ["student-service/parents belongs to parents: imports must not write it"]
        )

        listed["also"] = {"students": "", "imports": "loads the first list"}
        errors = self.mod.check_table_writers(self.root, writers)
        self.assertEqual(errors, ["student-service/parents: students needs a reason"])

    def test_a_table_entry_that_is_no_longer_needed_must_go(self):
        self.write_sql("parents", "INSERT INTO parents (name) VALUES ($1)")
        writers = {"student-service/parents": {"owner": "parents", "also": {"students": "why"}}}
        errors = self.mod.check_table_writers(self.root, writers)
        self.assertEqual(errors, ["student-service/parents: students no longer writes it"])

    def test_locks_upserts_tests_and_seeds_are_not_second_writers(self):
        self.write_sql("parents", "INSERT INTO parents (name) VALUES ($1) DO UPDATE SET name = $1")
        self.write_sql("students", "SELECT id FROM parents FOR UPDATE OF parents")
        self.write_sql("graduations", "SELECT id FROM parents FOR NO KEY UPDATE")
        write = 'sqlx::query("INSERT INTO parents (name) VALUES ($1)")'
        self.write("services/student-service/src/seeds/parents.rs", f"fn seed() {{ {write} }}\n")
        self.write(
            "services/student-service/src/modules/enrollments/repo.rs",
            f"fn save() {{}}\n\n#[cfg(test)]\nmod tests {{ fn t() {{ {write} }} }}\n",
        )
        self.assertEqual(self.mod.check_table_writers(self.root, {}), [])

    def write_list_contract(self, path: str, row: dict, listed: bool = True) -> None:
        page = {"data": {"type": "array", "items": {"$ref": "#/components/schemas/Row"}}}
        if listed:
            page["meta"] = {"type": "object"}
        answer = {"200": {"content": {"application/json": {"schema": {"properties": page}}}}}
        contract = {
            "paths": {path: {"get": {"responses": answer}}},
            "components": {"schemas": {"Row": {"properties": row}}},
        }
        self.write("contracts/employee/openapi.json", json.dumps(contract))

    def test_an_endpoint_says_who_may_call_it(self):
        def endpoint(name: str, security: str, arguments: str) -> str:
            return f"#[utoipa::path(\n    get,{security}\n)]\npub async fn {name}(\n    {arguments}\n) -> Answer {{}}\n"

        path = "services/x-service/src/http.rs"
        token = 'security(("provisioningToken" = [])),'
        fine = [
            endpoint("handle_list", "", "caller: AuthenticatedUser,"),
            endpoint("handle_news", "security(()),", "State(state): State<X>,"),
            endpoint("handle_batch", token, "_token: ProvisioningToken,"),
        ]
        self.write(path, "\n".join(fine))
        self.assertEqual(self.mod.check_endpoint_callers(self.root), [])
        self.write(path, endpoint("handle_open", "", "State(state): State<X>,"))
        self.assertEqual(
            self.mod.check_endpoint_callers(self.root), [f"{path}: handle_open must say security(())"]
        )
        for described in (
            "responses((status = 401)),",
            "params(Page), responses((status = 400)),",
            "request_body = Loan, responses((status = 422)),",
            "responses((status = 404, body = ErrorEnvelope)),",
        ):
            self.write(path, endpoint("handle_mine", described, "caller: AuthenticatedUser,"))
            self.assertEqual(len(self.mod.check_endpoint_callers(self.root)), 1, described)
        described = "responses((status = 400), (status = 404)),"
        self.write(path, endpoint("handle_mine", described, "caller: AuthenticatedUser,"))
        self.assertEqual(self.mod.check_endpoint_callers(self.root), [])

    def test_a_setting_for_a_duration_has_the_unit_in_its_value(self):
        self.write("services/x-service/.env.example", "PORT=1\nUPSTREAM_TIMEOUT_MS=10\n# KEEP_DAYS=3\nCACHE_TTL=60s\n")
        errors = self.mod.check_duration_names(self.root)
        self.assertEqual(len(errors), 2)
        self.assertIn("UPSTREAM_TIMEOUT_MS", errors[0])
        self.assertIn("KEEP_DAYS", errors[1])

    def test_rejects_a_list_that_shows_personal_fields_to_every_reader(self):
        self.write_list_contract("/employees", {"name": {}, "nik": {"type": "string"}})
        errors = self.mod.check_personal_lists(self.root)
        self.assertEqual(errors, ["employee GET /employees: a list must not return nik outside personal"])

    def test_accepts_personal_fields_behind_their_own_permission(self):
        personal = {"properties": {"nik": {}, "birthDate": {}}}
        self.write_list_contract("/employees", {"name": {}, "personal": personal})
        self.assertEqual(self.mod.check_personal_lists(self.root), [])

    def test_accepts_one_record_and_listed_exceptions(self):
        self.write_list_contract("/employees/me", {"nik": {}}, listed=False)
        self.assertEqual(self.mod.check_personal_lists(self.root), [])
        self.write_list_contract("/employees", {"nik": {}})
        allowed = {("employee", "/employees"): {"nik"}}
        self.assertEqual(self.mod.check_personal_lists(self.root, allowed), [])

    def test_an_exception_that_is_no_longer_needed_must_go(self):
        self.write_list_contract("/employees", {"name": {}})
        allowed = {("employee", "/employees"): {"nik"}}
        errors = self.mod.check_personal_lists(self.root, allowed)
        self.assertEqual(errors, ["employee /employees no longer returns nik: remove the exception"])


if __name__ == "__main__":
    unittest.main()
