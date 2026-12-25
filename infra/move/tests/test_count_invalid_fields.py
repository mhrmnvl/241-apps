import json
import re
import unittest

import support
from compare_schemas import PG_USER, apply
from copy_db import Server
from count_invalid_fields import COLUMNS, RULES, count

SERVER = Server(f"docker exec -i -e PGUSER={PG_USER} {support.CONTAINER}")
COLUMN_LENGTH = 255
RULE_FILE = support.MOVE.parents[1] / "docs/standards/field-rules.json"
EXAMPLES = [e for e in json.loads(RULE_FILE.read_text()) if len(e["input"]) <= COLUMN_LENGTH]


class CountInvalidFields(unittest.TestCase):
    def test_every_stored_form_is_accepted_and_every_wrong_value_is_counted(self):
        for example in EXAMPLES:
            pattern = re.compile(RULES[example["field"]])
            with self.subTest(example["field"], input=example["input"]):
                if example["ok"]:
                    self.assertTrue(pattern.match(example["value"]))
                else:
                    self.assertIsNone(pattern.match(example["input"]))

    def test_every_column_exists_and_only_wrong_values_count(self):
        for database, tables in COLUMNS.items():
            name = support.name(database + "_fields")
            self.addCleanup(support.drop, name)
            apply(support.PG, name, support.new_migrations(database))
            for table, columns in tables.items():
                for column, rule in columns.items():
                    self.assertEqual(count(SERVER, name, table, column, rule), (0, 0))
        support.psql(name, "CREATE TABLE people (nik text); INSERT INTO people VALUES ('3204010101100001'), ('1'), (''), (NULL)")
        self.assertEqual(count(SERVER, name, "people", "nik", "nik"), (1, 2))


if __name__ == "__main__":
    unittest.main()
