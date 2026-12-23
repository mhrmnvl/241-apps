import re
import unittest
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

import support
from compare_schemas import DATABASES, apply, compare, load, norm, production_query, replace_generated

QUERIES = {
    "academic": 71, "admission": 20, "assessment": 24, "correspondence": 9, "exam": 3, "finance": 66,
    "hr": 34, "identity": 6, "inventory": 22, "portal": 9, "presence": 16, "student": 4,
}


def read(db):
    return (support.MOVE / "queries" / (db + ".sql")).read_text()


class QueryFiles(unittest.TestCase):
    def test_number_of_queries_equals_the_report(self):
        found = {db: len(re.findall(r"SELECT '(?:rejected|rounded|unreadable|note)' AS kind", read(db)))
                 for db in DATABASES}
        self.assertEqual(found, QUERIES)

    def test_files_only_read(self):
        for db in DATABASES:
            text = read(db)
            self.assertNotIn("--", text)
            bare = re.sub(r"'(?:[^']|'')*'", "''", text)
            for statement in filter(None, (part.strip() for part in bare.split(";"))):
                self.assertRegex(statement, r"^(SELECT|WITH)\b", db)
                self.assertNotRegex(
                    statement,
                    r"(?i)\b(insert|update|delete|drop|alter|create|truncate|grant|copy|call|do|set|into)\b", db)

    def test_every_file_runs_on_the_empty_old_schema(self):
        def found(db):
            name = support.name("query_" + db)
            self.addCleanup(support.drop, name)
            apply(support.PG, name, support.old_migrations(db))
            return support.PG.psql(name, read(db), readonly=True).strip()

        with ThreadPoolExecutor(max_workers=3) as pool:
            self.assertEqual(dict(zip(DATABASES, pool.map(found, DATABASES))), dict.fromkeys(DATABASES, ""))

    def test_a_refused_row_is_found_with_kind_rule_table_and_id(self):
        name = support.name("refused")
        self.addCleanup(support.drop, name)
        apply(support.PG, name, support.old_migrations("student"))
        table = "students"
        columns = load(support.PG, name)["tables"][table]
        self.assertIn("child_order", columns)
        support.psql(name, "ALTER TABLE students DISABLE TRIGGER ALL;" + "".join(
            'ALTER TABLE students ALTER "{}" DROP NOT NULL;'.format(c) for c in columns if c != "id")
            + "INSERT INTO students (id, child_order) VALUES ('00000000-0000-4000-8000-000000000001', 31);")
        found = [line.split("|") for line in support.psql(name, read("student")).splitlines()]
        self.assertEqual([(r[0], r[-2], r[-1]) for r in found if "child_order" in r[1]],
                         [("rejected", "students", "00000000-0000-4000-8000-000000000001")])

    def test_the_same_lesson_order_is_refused_only_within_one_type(self):
        name = support.name("lesson_order")
        self.addCleanup(support.drop, name)
        apply(support.PG, name, support.old_migrations("academic"))
        types = ["00000000-0000-4000-8000-00000000000{}".format(n) for n in (1, 2)]
        slot = """INSERT INTO time_slots (id, name, start_time, end_time, "order", type_id)
            VALUES (gen_random_uuid(), 'Jam', '07:00', '07:40', 2, '{}');"""
        support.psql(name, "ALTER TABLE time_slots DISABLE TRIGGER ALL;" + "".join(map(slot.format, types)))
        self.assertEqual(support.psql(name, read("academic")).strip(), "")
        support.psql(name, slot.format(types[0]))
        self.assertEqual({line.split("|")[-2] for line in support.psql(name, read("academic")).splitlines()},
                         {"time_slots"})


class Comparison(unittest.TestCase):
    def setUp(self):
        def col(name, kind, notnull=False):
            return {"t": "a", "c": name, "type": kind, "notnull": notnull, "default": None,
                    "generated": "", "identity": ""}

        def cat(cols, enums=None, constraints=None, indexes=None):
            tables = defaultdict(dict)
            for c in cols:
                tables[c["t"]][c["c"]] = c
            return {"tables": tables, "enums": enums or {}, "constraints": constraints or [],
                    "indexes": indexes or [], "others": [], "rows": {}}

        self.old = cat([col("s", '"S"'), col("gone", "text")], {"S": ["X", "Y"]})
        self.new = cat([col("s", "text", True)], constraints=[
            {"t": "a", "name": "k", "kind": "c", "cols": ["s"],
             "def": "CHECK (s = ANY (ARRAY['X'::text, 'Z'::text]))"}],
            indexes=[{"t": "a", "name": "i", "unique": True, "primary": False,
                      "def": "CREATE UNIQUE INDEX i ON public.a USING btree (lower(s))",
                      "keys": ["lower(s)"], "where": None, "nulls_equal": False}])

    def test_spelling_without_meaning_is_removed(self):
        self.assertEqual(norm("('A'::character varying)::text"), "('A')")
        self.assertEqual(norm("CURRENT_TIMESTAMP"), norm("now()"))

    def test_differences_are_found(self):
        diff = compare(self.old, self.new)
        self.assertEqual(diff["Allowed values"], ["`a.s` **rejected: ['Y']** new: ['Z']"])
        self.assertEqual(diff["Null rules"], ["`a.s` NULL to **NOT NULL**"])
        self.assertEqual(diff["Columns only in NestJS"], ["`a.gone` text NULL"])
        self.assertEqual(diff["Unique rules only in Rust"], ["`UNIQUE a USING btree (lower(s))`"])
        self.assertFalse(any(compare(self.old, self.old).values()))

    def test_every_difference_that_refuses_a_row_gets_a_query(self):
        made, skipped = production_query("x", self.old, self.new)
        for part in ('"s" IS NULL', "IS FALSE", "PARTITION BY lower(s)"):
            self.assertIn(part, made)
        self.assertEqual(made.count("AS kind"), 3)
        self.assertEqual(skipped, [])

    def test_writing_again_keeps_the_hand_written_block(self):
        text = "SELECT 1;\n\nWITH generated AS (\nold\n);\n"
        self.assertEqual(replace_generated(text, "WITH generated AS (\nnew\n);\n"),
                         "SELECT 1;\n\nWITH generated AS (\nnew\n);\n")
        self.assertEqual(replace_generated("", "WITH generated AS ();\n"), "WITH generated AS ();\n")


if __name__ == "__main__":
    unittest.main()
