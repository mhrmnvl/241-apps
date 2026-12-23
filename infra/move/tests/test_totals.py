import json
import re
import unittest

import support
from compare_schemas import DATABASES, apply
from samples import applied
from test_rules import folder_names

ID = "00000000-0000-4000-8000-{:012d}".format


class Totals(unittest.TestCase):
    def setUp(self):
        self.old, self.target = support.name("totals_old"), support.name("totals_new")
        self.addCleanup(support.drop, self.old, self.target)

    def start(self, db):
        folder = support.move_files(self, db)
        apply(support.PG, self.old, support.old_migrations(db))
        support.psql(self.old, applied(folder_names(db)))
        return folder

    def copy(self, db, folder):
        return support.copy(db, self.old, self.target, folder, support.fake_migrate(folder / "new"))

    def test_every_database_has_totals_that_only_read(self):
        for db in DATABASES:
            text = (support.MOVE / "totals" / (db + ".sql")).read_text()
            self.assertNotIn("--", text)
            self.assertNotRegex(text, r"(?i)\b(insert|update|delete|drop|alter|create|truncate|set|public|nest)\b")
            self.assertRegex(text, r"^SELECT")

    def test_counters_of_inventory(self):
        folder = self.start("inventory")
        place = "INSERT INTO inventory_locations (id, code, name) VALUES ('{}', 'L', 'x');".format(ID(9))
        assets = "".join("""INSERT INTO inventory_assets (id, asset_number, name, category_id, purchase_date, purchase_price, updated_at)
            SELECT '{}', 'A{}', 'x', id, now(), 0, now() FROM inventory_categories LIMIT 1;""".format(ID(n), n) for n in (1, 2, 3, 4))
        units = "".join("""INSERT INTO inventory_asset_units
            (id, asset_id, unit_number, current_book_value, condition_id, status_id, location_id, deleted_at, updated_at)
            SELECT '{}', '{}', '{}', 0, c.id, s.id, l.id, {}, now() FROM inventory_conditions c, inventory_statuses s, inventory_locations l LIMIT 1;""".format(
                ID(10 + n), ID(asset), number, deleted) for n, (asset, number, deleted) in enumerate([
                    (1, "A1-01", "NULL"), (1, "A1-07", "now()"), (2, "LAB-A", "NULL"), (2, "LAB-2-03", "NULL"),
                    (3, "LAB-B", "NULL"), (3, "OLD-20261209001", "NULL")]))
        loans = "".join("""INSERT INTO inventory_loans (id, loan_number, requester_id, expected_return_date, purpose, status_id, updated_at)
            SELECT '{0}', 'LN-' || to_char(now() AT TIME ZONE 'Asia/Jakarta' - interval '{1} day', 'YYYYMMDD') || '-{2}',
              '{0}', now(), 'x', id, now() FROM inventory_statuses LIMIT 1;""".format(ID(n), days, seq)
                        for n, (days, seq) in enumerate([(0, "0002"), (0, "0011"), (1, "0040")], 30))
        support.psql(self.old, place + assets + units + loans)
        code, output, report = self.copy("inventory", folder)
        self.assertEqual(code, 0, output)
        self.assertEqual(support.psql(self.target, "SELECT asset_number, next_unit_seq FROM inventory_assets ORDER BY 1").split(),
                         ["A1|7", "A2|3", "A3|0", "A4|0"])
        self.assertEqual(support.psql(self.target, """SELECT loan_date = (now() AT TIME ZONE 'Asia/Jakarta')::date, last_seq
            FROM inventory_loan_counters""").split(), ["t|11"])
        self.assertEqual(support.psql(self.target, "SELECT count(*) FROM inventory_asset_counters").strip(), "0")
        self.assertEqual(report["notes"], ["unit number without a sequence, inventory_asset_units: 3 ({})".format(
            ", ".join(ID(n) for n in (12, 14, 15)))])

    def test_no_loan_today_gives_no_counter(self):
        folder = self.start("inventory")
        code, output, _ = self.copy("inventory", folder)
        self.assertEqual(code, 0, output)
        self.assertEqual(support.psql(self.target, "SELECT count(*) FROM inventory_loan_counters").strip(), "0")

    def test_a_wrong_rule_in_one_journal_line_makes_the_totals_differ(self):
        folder = self.start("finance")
        support.psql(self.old, """
            INSERT INTO accounts (id, code, name, type, normal_balance, updated_at) VALUES ('{0}', '1', 'x', 'ASSET', 'DEBIT', now());
            INSERT INTO journal_entries (id, entry_number, entry_date, description, source_type, created_by)
              VALUES ('{0}', '1', now(), 'x', 'MANUAL_ADJUSTMENT', '{0}');
            INSERT INTO journal_lines (id, journal_entry_id, line_order, account_id, debit, credit)
              VALUES ('{0}', '{0}', 1, '{0}', 5000, 0), ('{1}', '{0}', 2, '{0}', 0, 5000);""".format(ID(1), ID(2)))
        code, output, report = self.copy("finance", folder)
        self.assertEqual(code, 0, output)
        self.assertEqual((report["totals"]["journal, debit"], report["totals"]["journal, credit"]), ("5000.00", "5000.00"))
        rules = json.loads((folder / "rules.json").read_text())
        rules["finance"]["values"] = {"journal_lines.debit": {
            "copy": "CASE WHEN line_order = 1 THEN debit + 1 ELSE debit END",
            "back": {"debit": "CASE WHEN line_order = 1 THEN debit - 1 ELSE debit END"}}}
        (folder / "rules.json").write_text(json.dumps(rules))
        code, output, report = self.copy("finance", folder)
        self.assertEqual(code, 1)
        self.assertEqual(report["problem"], "the totals differ: journal, debit")

    def test_the_pay_of_one_run_is_not_written_down(self):
        text = (support.MOVE / "totals/hr.sql").read_text()
        amounts = [part for part in text.split("UNION ALL") if "sum(" in part]
        self.assertEqual(len(amounts), 1)
        self.assertNotRegex(amounts[0], "GROUP BY|payroll_run_id")

    def test_identity_labels_hold_role_codes_and_no_people(self):
        folder = self.start("identity")
        support.psql(self.old, """
            INSERT INTO users (id, identifier, updated_at) VALUES ('{0}', 'santri-rahasia', now());
            INSERT INTO roles (id, code, name, updated_at) VALUES ('{0}', 'TEACHER', 'x', now());
            INSERT INTO user_roles VALUES ('{0}', '{0}');""".format(ID(1)))
        code, output, report = self.copy("identity", folder)
        self.assertEqual(code, 0, output)
        self.assertEqual(report["totals"], {"users, active": "1", "role TEACHER": "1"})
        self.assertFalse(re.search("rahasia", output + json.dumps(report)))


if __name__ == "__main__":
    unittest.main()
