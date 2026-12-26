import importlib.util
import pathlib
import tempfile
import unittest

SCRIPT_PATH = pathlib.Path(__file__).with_name("check-sql.py")


def load_module():
    spec = importlib.util.spec_from_file_location("check_sql", SCRIPT_PATH)
    if spec is None or spec.loader is None:
        raise ImportError(f"Cannot load {SCRIPT_PATH}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class CheckSqlTest(unittest.TestCase):
    def setUp(self):
        self.mod = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.service = pathlib.Path(self.tmp.name) / "services" / "loan-service"
        (self.service / "src").mkdir(parents=True)

    def tearDown(self):
        self.tmp.cleanup()

    def find(self, **files: str) -> tuple[list[str], int]:
        for name, source in files.items():
            (self.service / "src" / f"{name}.rs").write_text(source, encoding="utf-8")
        queries, skipped = self.mod.find_queries(self.service / "src")
        return [query for _, query in queries], skipped

    def test_reads_text_raw_text_and_constants(self):
        found = self.find(
            repo='const ALL: &str = "SELECT \\\n    1";\n'
            'fn a() { sqlx::query("SELECT \\"a\\" FROM b"); }\n'
            'fn b() { sqlx::query_as::<_, Row>(r#"SELECT "c""#); }\n'
            "fn c() { query_scalar(ALL).bind(x); }\n"
        )
        self.assertEqual(found, (['SELECT "a" FROM b', 'SELECT "c"', "SELECT 1"], 0))

    def test_fills_constants_of_this_file_before_those_of_another(self):
        found = self.find(
            consts='const COLUMNS: &str = "id";\nconst LIMIT: i64 = 1_000;\n',
            repo='const COLUMNS: &str = "name";\n'
            'fn a() { let sql = format!("SELECT {COLUMNS}, \'{{}}\' LIMIT {}", LIMIT);\n'
            "    sqlx::query(sqlx::AssertSqlSafe(sql)); }\n"
            'fn b() { sqlx::query(AssertSqlSafe(format!("SELECT {LIMIT}"))); }\n',
        )
        self.assertEqual(found, (["SELECT name, '{}' LIMIT 1000", "SELECT 1000"], 0))

    def test_counts_what_is_only_known_while_the_program_runs(self):
        found = self.find(
            repo='fn a(column: &str) { sqlx::query(AssertSqlSafe(format!("SELECT {column}"))); }\n'
            'fn b() { let sql = if x { "SELECT 1" } else { "SELECT 2" }; sqlx::query(sql); }\n'
            'fn c() { let sql = "SELECT 1"; }\nfn d(sql: &str) { sqlx::query(sql); }\n'
        )
        self.assertEqual(found, ([], 3))

    def test_leaves_out_tests_and_commands_that_cannot_be_prepared(self):
        found = self.find(
            repo='fn a() { sqlx::query("SET TRANSACTION READ ONLY"); }\n'
            '#[cfg(test)]\nmod tests { fn b() { sqlx::query("SELECT 1"); } }\n'
        )
        self.assertEqual(found, ([], 0))

    def test_finds_a_wrong_column_and_accepts_a_type_that_comes_from_the_bind(self):
        (self.service / "migrations").mkdir()
        (self.service / "migrations" / "0001_loans.sql").write_text("CREATE TABLE loans (id int);")
        self.find(
            repo='fn a() { sqlx::query("SELECT id FROM loans WHERE $1 IS NULL"); }\n'
            'fn b() { sqlx::query("SELECT due FROM loans"); }\n'
        )
        errors, checked, _ = self.mod.check_service(self.service)
        self.assertEqual(checked, 2)
        self.assertEqual(
            errors, ['services/loan-service/src/repo.rs:2: column "due" does not exist']
        )


if __name__ == "__main__":
    unittest.main()
