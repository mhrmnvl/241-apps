import argparse
import re
import uuid
from pathlib import Path

from compare_schemas import load
from copy_db import Server, by_parent, ident, literal

ROWS = 4
OUTSIDE = (("users", r"user_id|author_id|\w+_by(_id)?"), ("employees", r"(author_)?employee_id"),
           ("students", "student_id"), ("student_enrollments", "enrollment_id"), ("classrooms", "classroom_id"),
           ("semesters", "semester_id"), ("academic_years", "academic_year_id"), ("grades", "grade_id"),
           ("subjects", "subject_id"), ("teaching_assignments", "teaching_assignment_id"))


def made(table, row, column="id"):
    seed = uuid.uuid5(uuid.NAMESPACE_OID, "{}.{}.{}".format(table, column, row))
    return literal(str(uuid.UUID(bytes=seed.bytes, version=4)))


OWN = {
    "inventory": {"inventory_statuses": {"system_key": "NULL"}},
    "exam": {
        "exam_schedules": {"makeup_of_id": ["NULL", made("exam_schedules", 0)],
                           "package_id": [made("exam_packages", 0), "NULL"]},
        "exam_activities": {"offline_kind": ["NULL", "'WRITTEN'"], "package_id": [made("exam_packages", 0), "NULL"]}},
    "finance": {"cashier_deposit_items": {
        "payment_id": [made("student_payments", 0), "NULL", "NULL"],
        "savings_transaction_id": ["NULL", made("student_savings_transactions", 1), "NULL"],
        "cash_transaction_id": ["NULL", "NULL", made("cash_transactions", 2)]}},
}
CONTENT = [
    """'{"choices": [{"key": "A", "html": "a"}, {"key": "B", "html": "b"}], "answer": {"key": "A"}}'""",
    """'{"choices": [{"key": "A", "html": "a"}, {"key": "B", "html": "b"}], "answer": {"keys": ["A"]}}'""",
    """'{"answer": {"value": true}}'""",
    """'{"answer": {"accepted": ["a"], "ignoreCase": true, "ignoreHarakat": true}}'""",
    """'{"guideHtml": "a"}'"""]


def only(row, table):
    return ["NULL"] * row + [made(table, row)] + ["NULL"] * (ROWS - row)


LIVE = {
    "identity": {
        "users": {"is_active": "true"},
        "roles": {"code": ["'SUPER_ADMIN'", "'OPERATOR'", "'TEACHER'", "'STUDENT'", "'PARENT'"]},
        "user_roles": {"role_id": [made("roles", row) for row in (0, 1, 2, 3, 2)]},
        "addresses": {"school_unit_id": only(0, "school_units"),
                      "profile_id": ["NULL"] + [made("profiles", row) for row in range(1, ROWS + 1)]}},
    "academic": {
        "academic_settings": {"singleton": ["true"]},
        "grades": {"level": ["7", "8", "9", "10", "11"]},
        "extracurricular_schedules": {"start_time": "'08:00'", "end_time": "'09:00'"},
        "classroom_supervisors": {"employee_id": made("employees", ROWS)}},
    "student": {"student_enrollments": {"status": "'ACTIVE'"}},
    "hr": {
        "salary_assignments": {"amount": "1000.00", "rate": "NULL"},
        "salary_components": {"type": ["'BASE'", "'ALLOWANCE'", "'DEDUCTION'", "'ATTENDANCE_DRIVEN'", "'BASE'"],
                              "driver": ["NULL", "NULL", "NULL", "'LATE_COUNT'", "NULL"]}},
    "presence": {
        "leave_types": {"consumes_quota": "true", "annual_quota": "12"},
        "presence_corrections": {"field": ["'checkInAt'", "'checkOutAt'", "'status'", "'note'"]}},
    "inventory": {"inventory_transaction_types": {"direction": ["'IN'", "'OUT'", "'NONE'"]}},
    "portal": {
        "portal_media_usages": {"post_id": only(0, "portal_posts"), "agenda_id": only(1, "portal_agenda_entries"),
                                "album_id": only(2, "portal_gallery_albums"), "page_id": only(3, "portal_pages"),
                                "profile_id": only(4, "portal_school_profiles")},
        "portal_nav_items": {"page_id": [made("portal_pages", 0)], "route_key": "NULL", "external_url": "NULL"}},
    "admission": {
        "admission_document_types": {"requirement": ["'REQUIRED'", "'LATER'", "'OPTIONAL'"],
                                     "is_required": ["true", "false", "false"], "late_due_months": ["NULL", "3", "NULL"]},
        "admission_landing_sections": {"key": ["'hero'", "'life'", "'info'", "'steps'", "'faq'"]}},
    "assessment": {
        "report_cards": {"rapor_snapshot": "NULL"},
        "cocurricular_scores": {"level": ["'SB'", "'B'", "'C'", "'K'"]},
        "homeroom_records": {"promotion_status": ["'PROMOTED'", "'RETAINED'"]},
        "rdm_pushes": {"status": ["'SUCCESS'", "'FAILED'", "'SKIPPED'"], "step": ["'login'", "'send'"]},
        "rdm_settings": {"id": ["1"]},
        "score_submissions": {"weights": "'[]'", "rows": "'[]'"}},
    "exam": {
        "questions": {"type": ["'MULTIPLE_CHOICE'", "'MULTIPLE_RESPONSE'", "'TRUE_FALSE'", "'SHORT_ANSWER'", "'ESSAY'"]},
        "question_versions": {"content": CONTENT},
        "exam_answers": {"answer": """'{"key": "A"}'"""},
        "exam_policy_presets": {"name": ["'DAILY'", "'ASSIGNMENT'", "'MIDTERM'", "'FINAL'"]}},
    "finance": {
        "cash_transfers": {"from_cash_account_id": made("cash_accounts", 0), "to_cash_account_id": made("cash_accounts", 1)},
        "fund_transfers": {"from_fund_id": made("funds", 0), "to_fund_id": made("funds", 1)},
        "journal_lines": {"debit": ["1000.00", "0"], "credit": ["0", "1000.00"]},
        "student_fee_concessions": {"discount_type": ["'PERCENTAGE'", "'FIXED_AMOUNT'"], "discount_value": ["50.00", "5000.00"]}},
    "correspondence": {
        "outgoing_letters": {"letterhead_snapshot": "NULL", "signer_snapshot": "NULL", "decree_sections": "NULL"},
        "letter_templates": {"decree_sections": "NULL"}},
}


def foreign_keys(cat, tables):
    found = {}
    for constraint in cat["constraints"]:
        match = re.match(r'FOREIGN KEY \(([^)]+)\) REFERENCES "?(\w+)"?\(([^)]+)\)', constraint["def"])
        if match and constraint["t"] in tables and match.group(2) in tables:
            for column, target in zip(match.group(1).split(", "), match.group(3).split(", ")):
                found.setdefault(constraint["t"], {})[column.strip('"')] = (match.group(2), target.strip('"'))
    return found


class Samples:
    def __init__(self, db, old, new, live=False):
        self.old, self.new, self.live, self.count = old, new, live, ROWS + live
        self.own = dict(OWN.get(db, {}), **(LIVE.get(db, {}) if live else {}))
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
        limit = self.count
        for index in self.unique.get(table, []):
            if not index["where"] and len(index["keys"]) == 1 and index["keys"][0] in self.tables[table]:
                column = index["keys"][0]
                own = self.own.get(table, {}).get(column)
                if isinstance(own, list):
                    limit = min(limit, len(own))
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
        if self.live and column == "deleted_at":
            return "NULL"
        if row == self.count - 1 and self.nullable(table, column):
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
            parent = next((name for name, pattern in OUTSIDE if re.fullmatch(pattern, column)), None)
            return made(parent, row) if parent else made(table, row, column)
        if kind == "text" or kind.startswith("character"):
            size = min([int(n) for n in re.findall(r"\((\d+)\)", kind + self.new_type(table, column))] or [200])
            text = literal("{}{} {}".format(chr(65 + row), row + 1, column)[:size].strip())
            return "ARRAY[{}]".format(text) if kind.endswith("[]") else text
        if kind == "boolean":
            return "true" if row == 0 else "false"
        if kind in ("integer", "smallint", "bigint"):
            if re.fullmatch("(start_)?year", column):
                return str(2020 + row)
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
        lines = ["TRUNCATE {} CASCADE;".format(", ".join(map(ident, self.order)))] if self.live else []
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


def main():
    ap = argparse.ArgumentParser(description="Fill an empty old database with made-up rows for the rehearsal")
    ap.add_argument("database")
    ap.add_argument("--old", required=True, type=Path, help="folder with the old services")
    ap.add_argument("--new", required=True, type=Path)
    ap.add_argument("--pg", required=True)
    args = ap.parse_args()
    db, model, server = args.database, args.database + "_model", Server(args.pg)
    service = args.database + "-service"
    old = sorted((args.old / service / "prisma/migrations").glob("*/migration.sql"))
    renamed = {"hr-service": "employee-service"}.get(service, service)
    new = sorted((args.new / renamed / "migrations").glob("*.sql"))
    for name, files in ((db, old), (model, new)):
        server.psql(name, "".join("BEGIN;\n{}\n;COMMIT;\n".format(path.read_text()) for path in files))
    server.psql(db, Samples(db, load(server, db), load(server, model), live=True).sql())
    server.psql(db, applied([path.parent.name for path in old]))


if __name__ == "__main__":
    main()
