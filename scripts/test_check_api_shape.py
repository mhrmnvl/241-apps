import importlib.util
import json
import pathlib
import re
import tempfile
import unittest


SCRIPT_PATH = pathlib.Path(__file__).with_name("check-api-shape.py")
BODY = {"application/json": {"schema": {"$ref": "#/components/schemas/Answer"}}}


def load_module():
    spec = importlib.util.spec_from_file_location("check_api_shape", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class ApiShapeTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = pathlib.Path(self.tmp.name)

    def errors(self, paths: dict, schemas: dict | None = None, exceptions: dict | None = None):
        for path, operations in paths.items():
            for method, operation in operations.items():
                operation.setdefault("operationId", f"{method} {path}")
                names = re.findall(r"\{(\w+)\}", path)
                own = [{"in": "path", "name": name} for name in names]
                operation.setdefault("parameters", own)
        schemas = {"Answer": {"properties": {"data": {}}}} | (schemas or {})
        contract = {"paths": paths, "components": {"schemas": schemas}}
        target = self.root / "contracts/library/openapi.json"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(json.dumps(contract), encoding="utf-8")
        return self.mod.check(self.root, exceptions or {})

    def query(self, *names: str) -> dict:
        parameters = [{"in": "query", "name": name} for name in names]
        return {"/titles": {"get": {"parameters": parameters}}}

    def test_the_repository_passes(self):
        self.assertEqual(self.mod.check(SCRIPT_PATH.resolve().parent.parent), [])

    def test_a_delete_or_an_action_without_a_result_answers_204(self):
        empty = {"/titles/{id}": {"delete": {"responses": {"204": {}, "404": {"content": BODY}}}}}
        self.assertEqual(self.errors(empty), [])
        body = {"/titles/{id}": {"delete": {"responses": {"200": {"content": BODY}}}}}
        name = "library DELETE /titles/{id}: answers with a body"
        self.assertEqual(self.errors(body), [name])
        self.assertEqual(self.errors(body, exceptions={name: "reason"}), [])
        action = {"/titles/{id}/hide": {"post": {"responses": {"200": {}}}}}
        self.assertEqual(self.errors(action), ["library POST /titles/{id}/hide: answers 200 without a body"])

    def test_references_operation_ids_and_path_parameters_fit(self):
        lost = {"$ref": "#/components/responses/Lost"}
        paths = {
            "/loans/{id}": {
                "get": {"operationId": "same", "responses": {"404": lost}},
                "put": {"operationId": "same", "parameters": []},
            },
            "/fines": {"get": {"operationId": "", "parameters": [{"in": "query", "name": "page"}] * 2}},
        }
        self.assertEqual(
            self.errors(paths),
            [
                "library: #/components/responses/Lost does not exist",
                "library PUT /loans/{id}: operationId 'same' is empty or used twice",
                "library PUT /loans/{id}: path parameters differ from the path",
                "library GET /fines: operationId '' is empty or used twice",
                "library GET /fines: a parameter stands there twice",
            ],
        )

    def test_an_exception_that_is_no_longer_needed_must_go(self):
        self.assertEqual(self.errors({}, exceptions={"old": "reason"}), ["old: remove the exception"])

    def test_search_and_date_ranges_have_one_name(self):
        self.assertEqual(self.errors(self.query("search", "fromDate", "toDate", "asOfDate")), [])
        self.assertEqual(
            self.errors(self.query("keyword", "from")),
            [
                "library GET /titles: search parameter keyword",
                "library GET /titles: date range parameter from",
            ],
        )

    def test_meta_has_no_total_pages(self):
        answer = {"properties": {"meta": {"$ref": "#/components/schemas/Meta"}}}
        meta = {"properties": {"total": {}, "totalPages": {}}}
        paths = {"/titles": {"get": {"responses": {"200": {"content": BODY}}}}}
        self.assertEqual(
            self.errors(paths, {"Answer": answer, "Meta": meta}),
            ["library GET /titles: meta has totalPages"],
        )

    def test_a_date_property_has_a_format(self):
        properties = {
            "loanDate": {"type": "string", "format": "date"},
            "returnDate": {"oneOf": [{"type": "null"}, {"type": "string", "format": "date-time"}]},
            "showHijriDate": {"type": ["boolean", "null"]},
            "dueDate": {"type": ["string", "null"]},
        }
        self.assertEqual(
            self.errors({}, {"Loan": {"properties": properties}}),
            ["library Loan.dueDate: a date without a format"],
        )

    def test_paths_name_the_owner(self):
        good = {"/loans/by-user/{userId}": {}, "/loans/active": {}}
        self.assertEqual(self.errors(good), [])
        for path in ("/loans/user/{userId}", "/loans/active/{userId}"):
            self.assertEqual(
                self.errors({path: {}}), [f"library {path}: name the owner as by-<owner>"]
            )


if __name__ == "__main__":
    unittest.main()
