import json
import unittest

import support
from compare_schemas import DATABASES, apply, load
from copy_db import ident
from samples import DROP_CHECKS, Samples, applied

RULES = json.loads((support.MOVE / "rules.json").read_text()) if (support.MOVE / "rules.json").exists() else {}


def folder_names(db):
    return [path.split("/")[-2] for path, _ in support.old_migrations(db)]


class Rules(unittest.TestCase):
    maxDiff = None

    def build(self, db):
        self.old, self.model, self.target = (support.name(db + "_" + part) for part in ("old", "model", "new"))
        self.addCleanup(support.drop, self.old, self.model, self.target)
        apply(support.PG, self.old, support.old_migrations(db))
        support.psql(self.old, DROP_CHECKS)
        self.files = support.move_files(self, db, queries=False)
        (self.files / "new/9999_drop_checks.sql").write_text(DROP_CHECKS)

    def fill(self, db):
        apply(support.PG, self.model, support.new_migrations(db))
        support.psql(self.old, Samples(db, load(support.PG, self.old), load(support.PG, self.model)).sql())

    def copy(self, db, migrate=None, **more):
        support.psql(self.old, applied(folder_names(db)))
        code, output, report = support.copy(
            db, self.old, self.target, self.files, migrate or support.fake_migrate(self.files / "new"), **more)
        self.assertEqual(code, 0, output)
        return report

    def every_column_arrives(self, db):
        self.build(db)
        self.fill(db)
        tables = load(support.PG, self.old)["tables"]
        empty = support.psql(self.old, " UNION ALL ".join(
            "SELECT '{0}.{1}' WHERE NOT EXISTS (SELECT 1 FROM {2} WHERE {3} IS NOT NULL)".format(t, c, ident(t), ident(c))
            for t in tables for c in tables[t])).split()
        self.assertEqual(empty, [])
        report = self.copy(db)
        rules = RULES[db]
        self.assertEqual(set(report["tables"]), set(tables) - set(rules.get("skipTables", {})))
        for table, numbers in report["tables"].items():
            self.assertGreaterEqual(numbers["before"], 2, table)
            self.assertEqual(numbers["before"] + numbers["putBack"], numbers["after"], table)
            self.assertEqual((numbers["missing"], numbers["extra"]), (0, 0), table)
        self.assertGreaterEqual(len(report["totals"]), 2)
        kept = {table for table, rows in report["startRows"].items() if rows["putBack"]}
        self.assertLessEqual(kept, set(rules.get("keepStart", [])))
        return report

    def test_migrations_are_those_of_production(self):
        self.assertEqual({db: RULES[db]["migrations"] for db in DATABASES}, {db: folder_names(db) for db in DATABASES})

    def test_the_only_rows_put_back_are_the_two_decided_ones(self):
        self.assertEqual({db: rules["keepStart"] for db, rules in RULES.items() if rules.get("keepStart")},
                         {"academic": ["academic_settings"], "identity": ["file_categories"]})

    def test_missing_starting_rows_are_put_back_or_listed(self):
        self.build("academic")
        report = self.copy("academic")
        self.assertEqual(report["startRows"], {"academic_settings": {"putBack": ["t"], "missing": []}})
        self.assertEqual(support.psql(self.target, """SELECT default_passing_score,
            (SELECT count(*) FROM educations) FROM academic_settings""").strip(), "75|10")

    def test_starting_rows_with_another_id_stay_once_with_the_old_id(self):
        self.build("finance")
        apply(support.PG, self.model, support.new_migrations("finance"))
        tables = ["accounts", "funds", "transaction_categories", "fee_types", "fee_packages", "fee_package_items"]
        support.psql(self.old, """
            INSERT INTO accounts (id, code, name, type, normal_balance, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000001', '1100', 'Kas', 'ASSET', 'DEBIT', now());
            INSERT INTO funds (id, code, name, restriction, kind, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000002', 'SPP', 'SPP', 'UNRESTRICTED', 'OPERATIONAL', now());""")
        category = support.psql(self.model, """SELECT c.code, c.direction, c.scope FROM transaction_categories c
            JOIN funds f ON f.id = c.fund_id WHERE f.code = 'SPP' ORDER BY 1 LIMIT 1""").strip().split("|")
        fee, package = support.psql(self.model, """SELECT t.code, p.code FROM fee_package_items i
            JOIN fee_types t ON t.id = i.fee_type_id JOIN fee_packages p ON p.id = i.fee_package_id
            ORDER BY 1, 2 LIMIT 1""").strip().split("|")
        support.psql(self.old, """
            INSERT INTO transaction_categories (id, fund_id, code, name, direction, scope, coa_account_id, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000003', '00000000-0000-4000-8000-000000000002', '{0}', 'x', '{1}', '{2}',
                      '00000000-0000-4000-8000-000000000001', now());
            INSERT INTO fee_types (id, code, name, fund_id, category_id, receivable_coa_id, revenue_coa_id, billing_cycle, default_amount, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000004', '{3}', 'x', '00000000-0000-4000-8000-000000000002',
                      '00000000-0000-4000-8000-000000000003', '00000000-0000-4000-8000-000000000001',
                      '00000000-0000-4000-8000-000000000001', (enum_range(NULL::"BillingCycle"))[1], 0, now());
            INSERT INTO fee_packages (id, code, name, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000005', '{4}', 'x', now());
            INSERT INTO fee_package_items (id, fee_package_id, fee_type_id, amount, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000006', '00000000-0000-4000-8000-000000000005',
                      '00000000-0000-4000-8000-000000000004', 5, now());""".format(*category, fee, package))
        report = self.copy("finance")
        ids = [support.psql(self.target, "SELECT id FROM " + t).strip()[-1:] for t in tables]
        self.assertEqual(ids, ["1", "2", "3", "4", "5", "6"])
        rows = report["startRows"]
        starting = load(support.PG, self.model)["rows"]
        for table in tables:
            self.assertEqual(len(rows[table]["missing"]), starting[table] - 1, table)
        self.assertNotIn("SPP / " + category[0], rows["transaction_categories"]["missing"])
        self.assertNotIn(package + " / " + fee, rows["fee_package_items"]["missing"])
        self.assertIn("KAS_TUNAI", rows["cash_accounts"]["missing"])

    def test_old_scores_sent_to_rdm_arrive_without_a_refusal(self):
        self.build("assessment")
        self.fill("assessment")
        self.copy("assessment")
        old = support.psql(self.old, "SELECT count(*) FROM rdm_pushes").strip()
        self.assertGreaterEqual(int(old), 2)
        self.assertEqual(support.psql(self.target, "SELECT count(*), count(refusal) FROM rdm_pushes").strip(), old + "|0")

    def test_identity_with_the_real_program(self):
        self.build("identity")
        support.psql(self.old, """
            INSERT INTO permissions (id, code, module, action, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000001', 'students.read', 'students', 'read', now());
            INSERT INTO roles (id, code, name, updated_at)
              VALUES ('00000000-0000-4000-8000-000000000002', 'TEACHER', 'x', now()),
                     ('00000000-0000-4000-8000-000000000003', 'ACADEMIC_ADMIN', 'y', now());
            INSERT INTO role_permissions (role_id, permission_id)
              VALUES ('00000000-0000-4000-8000-000000000003', '00000000-0000-4000-8000-000000000001');""")
        report = self.copy("identity", "cargo run -q --manifest-path {} -p identity-service --bin identity-service -- --migrate".format(
            support.REPO / "Cargo.toml"), url=support.address())
        self.assertEqual(support.psql(self.target, """SELECT right(p.id::text, 1), right(r.id::text, 1)
            FROM permissions p, roles r WHERE p.code = 'students.read' AND r.code = 'TEACHER'""").strip(), "1|2")
        self.assertGreater(report["tables"]["permissions"]["added"], 100)
        self.assertEqual(report["startRows"]["file_categories"]["putBack"], ["PROFILE_AVATAR"])
        self.assertNotIn("permissions", report["startRows"])
        self.assertNotIn("roles", report["startRows"])
        grants = support.psql(self.target, """SELECT count(*), count(*) FILTER (WHERE p.code = 'students.read')
            FROM role_permissions g JOIN permissions p ON p.id = g.permission_id JOIN roles r ON r.id = g.role_id
            WHERE r.code = 'ACADEMIC_ADMIN'""").strip().split("|")
        self.assertGreater(int(grants[0]), 1)
        self.assertEqual(grants[1], "1")
        self.assertGreater(report["tables"]["role_permissions"]["added"], 1)
        personal = support.psql(self.target, """SELECT r.code
            FROM role_permissions g JOIN permissions p ON p.id = g.permission_id JOIN roles r ON r.id = g.role_id
            WHERE p.code = 'students.read-personal' AND r.code IN ('ACADEMIC_ADMIN', 'TEACHER')""").split()
        self.assertEqual(personal, ["ACADEMIC_ADMIN"])


def add(db):
    setattr(Rules, "test_every_column_of_{}_arrives".format(db), lambda self: self.every_column_arrives(db))


for database in DATABASES:
    add(database)


if __name__ == "__main__":
    unittest.main()
