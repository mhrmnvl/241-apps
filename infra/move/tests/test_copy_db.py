import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import support

ID = "00000000-0000-4000-8000-{:012d}".format
SECRET = "Santri Rahasia"

OLD = """
CREATE TYPE "Kind" AS ENUM ('SMALL', 'BIG');
CREATE TABLE _prisma_migrations (migration_name varchar(255), started_at timestamptz DEFAULT now(),
  finished_at timestamptz DEFAULT now(), rolled_back_at timestamptz);
CREATE TABLE zones (id uuid PRIMARY KEY, parent_id uuid REFERENCES zones (id), code varchar(10) NOT NULL,
  title varchar(50), kind "Kind" NOT NULL, kinds "Kind"[], amount numeric(15,2), made_at timestamp(3) NOT NULL,
  ended_at timestamp(3), data jsonb, unused text);
CREATE TABLE apples (id uuid PRIMARY KEY, zone_id uuid NOT NULL REFERENCES zones (id), weight double precision);
CREATE TABLE sessions (id uuid PRIMARY KEY);
"""
ROWS = """
INSERT INTO _prisma_migrations (migration_name) VALUES ('1_init'), ('2_more');
INSERT INTO zones VALUES
  ('{0}', '{1}', 'A', 'Zona A', 'SMALL', '{{BIG,SMALL}}', 1000.00, '2026-07-01 00:00:00.123', '2026-07-02 17:30', '{{"a": [1, null]}}', 'x'),
  ('{1}', NULL, 'B', NULL, 'BIG', NULL, NULL, '2026-12-31 23:59:59.999', NULL, NULL, NULL);
INSERT INTO apples VALUES ('{2}', '{0}', 0.1), ('{3}', '{1}', NULL);
INSERT INTO sessions VALUES ('{0}');
""".format(*(ID(n) for n in range(1, 5)))
NEW = """
CREATE TABLE zones (made_at timestamptz NOT NULL, id uuid PRIMARY KEY, parent_id uuid REFERENCES zones (id),
  code varchar(10) NOT NULL UNIQUE, title varchar(20) CHECK (title <> 'Santri Rahasia'),
  kind varchar(16) NOT NULL CHECK (kind IN ('SMALL', 'BIG')), kinds varchar(16)[], amount bigint,
  ended_at timestamptz, data jsonb, extra integer NOT NULL DEFAULT 0);
CREATE TABLE apples (id uuid PRIMARY KEY, zone_id uuid NOT NULL REFERENCES zones (id), weight double precision);
CREATE TABLE sessions (id uuid PRIMARY KEY);
INSERT INTO zones (id, code, title, kind, made_at) VALUES
  ('{0}', 'A', 'Mulai A', 'BIG', now()), ('{1}', 'KEEP', 'Mulai K', 'BIG', now());
INSERT INTO apples VALUES ('{2}', '{0}', 5);
""".format(*(ID(n) for n in range(91, 94)))
QUERY = """SELECT 'rounded' AS kind, 'amount | whole number' AS query, 'zones' AS "table", id
FROM zones WHERE amount <> trunc(amount)
UNION ALL SELECT 'note', 'remarkable', 'zones', id FROM zones WHERE code = 'B';
"""
RULES = {
    "migrations": ["1_init", "2_more"],
    "skipTables": {"sessions": "everybody logs in again"},
    "skipColumns": {"zones.unused": "never read"},
    "defaults": {"zones.extra": "starts at 0"},
    "startKeys": {"zones": "code", "apples": None},
    "keepStart": ["zones"],
}
SHOW = """SELECT json_agg(json_build_array(id, parent_id, code, title, kind, kinds, amount,
  extract(epoch FROM made_at), extract(epoch FROM ended_at), data, extra) ORDER BY id) FROM zones"""


class CopyDb(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.files = Path(folder.name)
        (self.files / "queries").mkdir()
        (self.files / "totals").mkdir()
        (self.files / "totals/student.sql").write_text("SELECT 'zones', sum(amount)::numeric(20,2) FROM zones;")
        (self.files / "new").mkdir()
        self.rules = json.loads(json.dumps(RULES))
        self.query, self.new = QUERY, NEW
        self.source, self.target = support.name("old"), support.name("new")
        self.addCleanup(support.drop, self.source, self.target)
        support.PG.create(self.source)
        support.psql(self.source, OLD + ROWS)

    def copy(self, *more):
        (self.files / "rules.json").write_text(json.dumps({"student": self.rules}))
        (self.files / "queries/student.sql").write_text(self.query)
        (self.files / "new/0001.sql").write_text(self.new)
        code, output, report = support.copy("student", self.source, self.target, self.files,
                                            support.fake_migrate(self.files / "new"), *more)
        self.assertNotIn("move-secret", output + json.dumps(report))
        return code, output, report

    def change_source(self, sql):
        support.psql(self.source, sql)

    def assertStops(self, *words, target=False):
        code, output, report = self.copy()
        self.assertEqual(code, 1, output)
        self.assertFalse(report["ok"])
        for word in words:
            self.assertIn(word, output)
            self.assertIn(word, report["problem"])
        self.assertEqual(support.exists(self.target), target)
        return output

    def test_every_value_arrives_unchanged(self):
        before = support.dump(self.source)
        code, output, report = self.copy()
        self.assertEqual(code, 0, output)
        found = json.loads(support.psql(self.target, SHOW))
        self.assertEqual(found[:2], [
            [ID(1), ID(2), "A", "Zona A", "SMALL", ["BIG", "SMALL"], 1000, 1782864000.123, 1783013400,
             {"a": [1, None]}, 0],
            [ID(2), None, "B", None, "BIG", None, None, 1798761599.999, None, None, 0]])
        self.assertEqual([row[2] for row in found], ["A", "B", "KEEP"])
        self.assertEqual(support.psql(self.target, "SELECT id, zone_id, weight FROM apples ORDER BY id").split(),
                         ["{}|{}|0.1".format(ID(3), ID(1)), "{}|{}|".format(ID(4), ID(2))])
        self.assertEqual(support.psql(self.target, "SELECT count(*) FROM sessions").strip(), "0")
        self.assertEqual(support.psql(self.target, "SELECT nspname FROM pg_namespace WHERE nspname IN ('nest', 'start')"), "")
        self.assertEqual(support.dump(self.source), before)

        self.assertTrue(report["ok"])
        self.assertEqual(report["tables"]["zones"], {"before": 2, "after": 3, "putBack": 1, "added": 0,
                                                     "missing": 0, "extra": 0})
        self.assertEqual(report["skipped"], {"sessions": {"rows": 1, "reason": "everybody logs in again"},
                                             "zones.unused": {"rows": 1, "reason": "never read"}})
        self.assertEqual(report["startRows"], {
            "zones": {"putBack": ["KEEP"], "missing": []},
            "apples": {"putBack": [], "missing": ["1 rows, there is no key to compare them with"]}})
        self.assertEqual(report["notes"], ["remarkable, zones: 1 ({})".format(ID(2))])
        self.assertIn("note: remarkable, zones: 1 ({})".format(ID(2)), output)
        self.assertEqual(report["totals"], {"zones": "1000.00"})
        self.assertGreater(report["seconds"], 0)

    def test_the_target_belongs_to_the_service_and_public_is_usable(self):
        self.copy()
        self.assertEqual(support.psql("postgres", """SELECT pg_get_userbyid(datdba), shobj_description(oid, 'pg_database')
            FROM pg_database WHERE datname = '{}'""".format(self.target)).strip(), "mts241|241-apps move")
        self.assertEqual(support.psql(self.target, """SELECT pg_get_userbyid(nspowner), has_schema_privilege('public', oid, 'USAGE'),
            has_schema_privilege('public', oid, 'CREATE') FROM pg_namespace WHERE nspname = 'public'""").strip(),
                         "pg_database_owner|t|f")

    def test_check_creates_nothing(self):
        code, output, report = self.copy("--check")
        self.assertEqual(code, 0, output)
        self.assertTrue(report["ok"])
        self.assertFalse(support.exists(self.target))
        self.assertIn("note: remarkable, zones: 1 ({})".format(ID(2)), output)
        self.change_source("UPDATE zones SET amount = 12.50 WHERE code = 'A'")
        code, output, report = self.copy("--check")
        self.assertEqual(code, 1)

    def test_an_unknown_migration_stops(self):
        self.change_source("INSERT INTO _prisma_migrations (migration_name) VALUES ('3_unknown')")
        self.assertStops("3_unknown")

    def test_a_missing_migration_stops(self):
        self.change_source("DELETE FROM _prisma_migrations WHERE migration_name = '2_more'")
        self.assertStops("2_more")

    def test_an_unfinished_migration_stops_and_a_rolled_back_one_does_not(self):
        self.change_source("""INSERT INTO _prisma_migrations (migration_name, finished_at, rolled_back_at)
            VALUES ('2_more', NULL, now())""")
        self.assertEqual(self.copy("--check")[0], 0)
        self.change_source("INSERT INTO _prisma_migrations (migration_name, finished_at) VALUES ('3_half', NULL)")
        self.assertStops("3_half", "not finished")

    def test_a_row_found_by_a_query_stops(self):
        self.change_source("UPDATE zones SET amount = 12.50, title = '{}' WHERE code = 'A'".format(SECRET))
        output = self.assertStops("rounded", "amount | whole number", "zones", ID(1))
        self.assertNotIn(SECRET, output)
        self.assertNotIn("12.5", output)

    def test_an_unknown_kind_of_finding_stops(self):
        self.query = QUERY.replace("'note'", "'strange'")
        self.assertStops("strange")

    def test_an_old_column_or_table_without_a_place_stops(self):
        self.change_source("ALTER TABLE apples ADD taste text; CREATE TABLE pears (id uuid PRIMARY KEY)")
        self.assertStops("apples.taste", "pears", target=True)

    def test_a_new_column_without_a_source_stops(self):
        self.new = NEW + "ALTER TABLE apples ADD owner uuid DEFAULT gen_random_uuid() NOT NULL;"
        self.assertStops("apples.owner", target=True)

    def test_a_new_table_without_a_rule_stops(self):
        self.new = NEW + "CREATE TABLE baskets (id int);"
        self.assertStops("new table baskets", target=True)
        self.rules["newTables"] = {"baskets": "starts empty"}
        self.assertEqual(self.copy()[0], 0)
        self.rules["newTables"]["zones"] = "is not new"
        self.assertStops("newTables names zones", target=True)

    def test_a_break_while_the_target_is_made_does_not_block_the_next_start(self):
        broken, wrapper = self.files / "broken", self.files / "pg"
        broken.write_text("")
        wrapper.write_text("""#!/bin/sh
if [ "$1" = psql ] && [ -e {0} ]; then
  cat >{0}.sql
  if grep -q '^COMMENT ON' {0}.sql; then
    rm {0}
    sed '/^COMMENT ON/,$d' {0}.sql | {1} "$@"
    exit 1
  fi
  {1} "$@" <{0}.sql
  exit
fi
exec {1} "$@"
""".format(broken, "docker exec -i -e PGUSER=mts241 " + support.CONTAINER))
        wrapper.chmod(0o755)
        self.addCleanup(support.drop, self.target + "_making")
        code, output, _ = self.copy("--pg", str(wrapper))
        self.assertEqual(code, 1, output)
        self.assertFalse(broken.exists())
        self.assertFalse(support.exists(self.target))
        code, output, _ = self.copy()
        self.assertEqual(code, 0, output)
        self.assertFalse(support.exists(self.target + "_making"))

    def test_an_unknown_pair_of_types_stops(self):
        self.new = NEW.replace("weight double precision", "weight integer")
        self.assertStops("apples.weight", "double precision", "integer", target=True)

    def test_starting_rows_without_a_rule_stop(self):
        del self.rules["startKeys"]["apples"]
        self.assertStops("apples", "startKeys", target=True)

    def test_a_rule_for_something_that_does_not_exist_stops(self):
        self.rules["skipColumns"]["zones.gone"] = "old"
        self.assertStops("zones.gone", target=True)

    def test_a_target_without_the_comment_is_never_dropped(self):
        support.PG.create(self.target)
        support.psql(self.target, "CREATE TABLE precious (id int)")
        self.assertStops(self.target, "241-apps move", target=True)
        self.assertEqual(support.psql(self.target, "SELECT count(*) FROM precious").strip(), "0")

    def test_the_source_can_not_be_the_target(self):
        self.target = self.source
        code, output, _ = self.copy()
        self.assertEqual(code, 1)
        self.assertEqual(support.psql(self.source, "SELECT count(*) FROM zones").strip(), "2")

    def test_a_rounded_amount_is_found_without_the_queries(self):
        self.query = "SELECT 1 WHERE false;"
        self.change_source("UPDATE zones SET amount = 12.50 WHERE code = 'A'")
        self.assertStops("zones", "1 rows of the old side", "1 rows of the new side", target=True)

    def test_a_text_that_does_not_fit_is_not_cut(self):
        self.change_source("UPDATE zones SET title = repeat('{}', 2) WHERE code = 'A'".format(SECRET))
        output = self.assertStops("character varying(20)", target=True)
        self.assertNotIn(SECRET, output)

    def test_an_error_during_the_copy_leaves_nothing_and_a_second_start_finishes(self):
        self.change_source("UPDATE zones SET title = '{}' WHERE code = 'B'".format(SECRET))
        output = self.assertStops("zones_title_check", target=True)
        self.assertNotIn(SECRET, output)
        self.assertEqual(support.psql(self.target, "SELECT code FROM public.zones ORDER BY code").split(), ["A", "KEEP"])
        self.assertEqual(support.psql(self.target, "SELECT count(*) FROM public.apples").strip(), "1")
        self.change_source("UPDATE zones SET title = 'Fine' WHERE code = 'B'")
        code, output, report = self.copy()
        self.assertEqual(code, 0, output)
        self.assertEqual(report["tables"]["apples"]["after"], 2)

    def test_rows_added_by_the_second_migrate_are_counted(self):
        (self.files / "new/sync").mkdir()
        (self.files / "new/sync/1.sql").write_text("""INSERT INTO zones (id, code, kind, made_at)
            VALUES (gen_random_uuid(), 'SYNC', 'BIG', now()) ON CONFLICT DO NOTHING""")
        self.rules["keepStart"] = []
        code, output, report = self.copy()
        self.assertEqual(code, 0, output)
        self.assertEqual(report["tables"]["zones"], {"before": 2, "after": 3, "putBack": 0, "added": 1,
                                                     "missing": 0, "extra": 0})
        self.assertEqual(report["startRows"]["zones"], {"putBack": [], "missing": ["KEEP"]})

    def test_rows_removed_by_the_second_migrate_stop(self):
        (self.files / "new/sync").mkdir()
        (self.files / "new/sync/1.sql").write_text("DELETE FROM apples WHERE weight IS NULL AND zone_id = '{}'".format(ID(2)))
        self.assertStops("apples", "1 rows less", target=True)

    def test_starting_rows_without_a_key_are_listed_when_the_old_table_is_empty(self):
        self.change_source("DELETE FROM apples")
        code, output, report = self.copy()
        self.assertEqual(code, 0, output)
        self.assertEqual(report["startRows"]["apples"],
                         {"putBack": [], "missing": ["1 rows, the old table is empty"]})
        self.assertEqual(support.psql(self.target, "SELECT count(*) FROM apples").strip(), "0")

    def test_a_rule_copies_a_renamed_column_and_reads_it_back(self):
        self.new = NEW.replace("code varchar(10) NOT NULL UNIQUE", "code varchar(10) NOT NULL UNIQUE, grams integer") \
            .replace("weight double precision", "tons double precision")
        self.rules["values"] = {"apples.tons": {"copy": "weight / 10", "back": {"weight": "tons * 10"}}}
        self.rules["defaults"]["zones.grams"] = "unknown"
        self.change_source("UPDATE apples SET weight = 20")
        code, output, _ = self.copy()
        self.assertEqual(code, 0, output)
        self.assertEqual(support.psql(self.target, "SELECT DISTINCT tons FROM apples").strip(), "2")
        self.rules["values"]["apples.tons"]["back"]["weight"] = "tons * 11"
        self.assertStops("apples", target=True)

    def test_a_migrate_command_that_fails_stops(self):
        self.new = "SELECT broken"
        self.assertStops("migrate", target=True)


class ShowReports(unittest.TestCase):
    def test_rows_left_behind_and_added_are_shown(self):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "student.json").write_text(json.dumps({
                "ok": True, "seconds": 1, "startRows": {}, "notes": ["remarkable, zones: 1 (x)"],
                "tables": {"zones": {"before": 2, "missing": 0, "extra": 0, "added": 3},
                           "apples": {"before": 2, "missing": 0, "extra": 0, "added": 0}},
                "skipped": {"zones.unused": {"rows": 4, "reason": "never read"}, "sessions": {"rows": 0, "reason": "empty"}}}))
            output = subprocess.check_output([sys.executable, str(support.MOVE / "show_reports.py"), folder, "student"]).decode()
        self.assertIn("note: remarkable, zones: 1 (x)", output)
        self.assertIn("zones.unused stays behind: 4 rows, never read", output)
        self.assertIn("zones: 3 rows added by the new system", output)
        self.assertNotIn("sessions", output)
        self.assertNotIn("apples", output)

    def test_the_reason_of_a_stop_is_shown(self):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "student.json").write_text(json.dumps({
                "ok": False, "seconds": 1, "startRows": {}, "notes": [], "tables": {}, "skipped": {},
                "problem": "unknown migration 1\nmissing migration 2"}))
            output = subprocess.check_output([sys.executable, str(support.MOVE / "show_reports.py"), folder, "student"]).decode()
        self.assertIn("  stopped: unknown migration 1\n  stopped: missing migration 2\n", output)


if __name__ == "__main__":
    unittest.main()
