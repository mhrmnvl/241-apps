import re
import uuid

from copy_db import by_parent, ident, literal

ROWS = 4
OWN = {"inventory": {"inventory_statuses": {"system_key": "NULL"}}}


def foreign_keys(cat, tables):
    found = {}
    for constraint in cat["constraints"]:
        match = re.match(r'FOREIGN KEY \(([^)]+)\) REFERENCES "?(\w+)"?\(([^)]+)\)', constraint["def"])
        if match and constraint["t"] in tables and match.group(2) in tables:
            for column, target in zip(match.group(1).split(", "), match.group(3).split(", ")):
                found.setdefault(constraint["t"], {})[column.strip('"')] = (match.group(2), target.strip('"'))
    return found


class Samples:
    def __init__(self, db, old, new):
        self.old, self.new, self.own = old, new, OWN.get(db, {})
        self.tables = {t: c for t, c in old["tables"].items() if t != "_prisma_migrations"}
        self.keys = foreign_keys(old, self.tables)
        for table, columns in foreign_keys(new, self.tables).items():
            for column, parent in columns.items():
                if column in self.tables[table]:
                    self.keys.setdefault(table, {}).setdefault(column, parent)
        parents = {t: {parent for parent, _ in columns.values()} for t, columns in self.keys.items()}
        self.order = by_parent(self.tables, parents)
        self.unique = {}
        for index in old["indexes"] + new["indexes"]:
            if index["unique"]:
                self.unique.setdefault(index["t"], []).append(index)

    def labels(self, table, column):
        return self.old["enums"].get(self.tables[table][column]["type"].replace("[]", "").strip('"'))

    def rows(self, table):
        limit = ROWS
        for index in self.unique.get(table, []):
            if not index["where"] and len(index["keys"]) == 1 and index["keys"][0] in self.tables[table]:
                column = index["keys"][0]
                if self.tables[table][column]["type"] == "boolean":
                    limit = min(limit, 2)
                elif self.labels(table, column):
                    limit = min(limit, len(self.labels(table, column)))
        return limit

    def nullable(self, table, column):
        new = self.new["tables"].get(table, {}).get(column)
        return not self.tables[table][column]["notnull"] and not (new and new["notnull"])

    def value(self, table, column, row):
        own = self.own.get(table, {}).get(column)
        if own is not None:
            return own[row % len(own)] if isinstance(own, list) else own
        if row == ROWS - 1 and self.nullable(table, column):
            return "NULL"
        if column in self.keys.get(table, {}):
            parent, target = self.keys[table][column]
            if parent == table:
                return self.value(table, target, row - 1) if row else (
                    "NULL" if self.nullable(table, column) else self.value(table, target, row))
            return self.value(parent, target, row % self.rows(parent))
        return self.plain(table, column, row)

    def plain(self, table, column, row):
        kind = self.tables[table][column]["type"]
        late = bool(re.search(r"end|until|expire|due|out", column))
        labels = self.labels(table, column)
        if labels:
            label = literal(labels[row % len(labels)])
            return "ARRAY[{}]::{}".format(label, kind) if kind.endswith("[]") else label
        if kind == "uuid":
            return literal(str(uuid.uuid5(uuid.NAMESPACE_OID, "{}.{}.{}".format(table, column, row))))
        if kind == "text" or kind.startswith("character"):
            size = min([int(n) for n in re.findall(r"\((\d+)\)", kind + self.new_type(table, column))] or [200])
            text = literal("{}{} {}".format(chr(65 + row), row + 1, column)[:size].strip())
            return "ARRAY[{}]".format(text) if kind.endswith("[]") else text
        if kind == "boolean":
            return "true" if row == 0 else "false"
        if kind in ("integer", "smallint", "bigint"):
            alone = any(index["keys"] == [column] for index in self.unique.get(table, []))
            return str((100 if alone else 1) + row)
        if kind == "integer[]":
            return "ARRAY[0, {}]".format(row + 1)
        if kind == "double precision":
            return "{}.1".format(row)
        if re.match(r"numeric\(\d+,2\)", kind):
            return "{}000.00".format(row + 1) if self.new_type(table, column) == "bigint" else "{}.25".format(row + 12)
        if kind == "jsonb":
            return """'{{"a": [{}, null, "x"]}}'""".format(row)
        if kind == "bytea":
            return r"'\x00ff'"
        if kind == "date":
            return "'2026-0{}-0{}'".format(8 if late else 7, row + 1)
        if kind.startswith("timestamp"):
            return "'2026-0{}-0{} 17:30:00.123'".format(8 if late else 7, row + 1)
        if kind.startswith("time"):
            return "'{:02d}:{}'".format(7 + row, "45" if late else "05")
        raise ValueError("no sample for {}.{}: {}".format(table, column, kind))

    def new_type(self, table, column):
        return self.new["tables"].get(table, {}).get(column, {"type": ""})["type"]

    def sql(self):
        lines = []
        for table in self.order:
            columns = list(self.tables[table])
            lines.append("INSERT INTO {} ({}) VALUES\n  {};".format(
                ident(table), ", ".join(ident(c) for c in columns), ",\n  ".join(
                    "({})".format(", ".join(self.value(table, c, row) for c in columns))
                    for row in range(self.rows(table)))))
        return "\n".join(lines)


DROP_CHECKS = """DO $$ DECLARE r record; BEGIN
FOR r IN SELECT conrelid::regclass AS t, conname FROM pg_constraint
  WHERE contype = 'c' AND connamespace = 'public'::regnamespace
LOOP EXECUTE format('ALTER TABLE %s DROP CONSTRAINT %I', r.t, r.conname); END LOOP; END $$;"""


def applied(names):
    return """CREATE TABLE _prisma_migrations (migration_name varchar(255) NOT NULL, finished_at timestamptz,
  rolled_back_at timestamptz);
INSERT INTO _prisma_migrations VALUES {};""".format(", ".join("({}, now(), NULL)".format(literal(n)) for n in names))
