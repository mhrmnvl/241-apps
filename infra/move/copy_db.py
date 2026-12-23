#!/usr/bin/env python3
import argparse
import csv
import io
import json
import os
import re
import shlex
import subprocess
import sys
import time
from collections import OrderedDict
from pathlib import Path
from urllib.parse import urlsplit

from compare_schemas import CATALOG_SQL, DATABASES

OWNER = "mts241"
COMMENT = "241-apps move"
STOPPING = ("rejected", "rounded", "unreadable")


class Stop(Exception):
    pass


def ident(name):
    return '"' + name.replace('"', '""') + '"'


def literal(text):
    return "'" + text.replace("'", "''") + "'"


def safe(stderr):
    lines = [line for line in stderr.splitlines() if re.search(r"\b(ERROR|FATAL|error):", line)]
    lines = [re.sub(r'^psql:<stdin>:\d+: ', "", line) for line in lines]
    lines = [re.sub(r'((?:syntax for type [\w ]+|token|JSON):|\bvalue) ".*', r"\1 ...", line) for line in lines]
    return "\n".join(lines[-5:]) or "no message"


class Server:
    def __init__(self, prefix):
        self.prefix = shlex.split(prefix)

    def psql(self, db, sql, *options):
        done = subprocess.run(
            self.prefix + ["psql", "-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1", "-v", "VERBOSITY=terse",
                           *options, "-d", db],
            input=sql.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if done.returncode:
            raise Stop(safe(done.stderr.decode()))
        return done.stdout.decode()

    def read(self, db, sql):
        sql = "SET default_transaction_read_only = on;\n" + sql
        return list(csv.reader(io.StringIO(self.psql(db, sql, "--csv"))))

    def json(self, db, sql):
        return json.loads(self.psql(db, "SET default_transaction_read_only = on;\n" + sql))

    def pipe(self, source, target):
        dump = subprocess.Popen(self.prefix + ["pg_dump", "-Fc", "-Z0", "-d", source],
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        restore = subprocess.Popen(
            self.prefix + ["pg_restore", "--no-owner", "--no-privileges", "--exit-on-error", "-d", target],
            stdin=dump.stdout, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        dump.stdout.close()
        restored = restore.communicate()[1].decode()
        dumped = dump.stderr.read().decode()
        dump.stderr.close()
        if dump.wait() or restore.returncode:
            raise Stop("dump and restore of {}: {}".format(source, safe(dumped + restored)))


def check_migrations(server, source, expected):
    rows = server.read(source, """SELECT migration_name, finished_at IS NOT NULL FROM _prisma_migrations
        WHERE rolled_back_at IS NULL ORDER BY migration_name""")
    found = [name for name, _ in rows]
    problems = ["migration {} is not finished".format(name) for name, done in rows if done != "t"]
    problems += ["unknown migration {}".format(name) for name in found if name not in expected]
    problems += ["missing migration {}".format(name) for name in expected if name not in found]
    if problems or found != sorted(expected):
        raise Stop("\n".join(problems) or "a migration is listed twice")


def check_rows(server, source, sql):
    groups = OrderedDict()
    for kind, query, table, row_id in server.read(source, sql):
        groups.setdefault((kind, query, table), []).append(row_id)
    texts = {key: "{}, {}: {} ({})".format(key[1], key[2], len(ids), ", ".join(ids[:10])) for key, ids in groups.items()}
    stops = ["{}: {}".format(key[0], text) for key, text in texts.items() if key[0] != "note"]
    if stops:
        raise Stop("\n".join(stops))
    return [text for key, text in texts.items() if key[0] == "note"]


def create_target(server, source, target):
    if source == target:
        raise Stop("source and target are the same database")
    found = server.read("postgres", "SELECT shobj_description(oid, 'pg_database') FROM pg_database WHERE datname = {}"
                        .format(literal(target)))
    if found and found[0] != [COMMENT]:
        raise Stop("{} exists without the comment '{}' and is not dropped".format(target, COMMENT))
    server.psql("postgres", "DROP DATABASE IF EXISTS {0} WITH (FORCE);\nCREATE DATABASE {0} OWNER {2} TEMPLATE template0;\n"
                "COMMENT ON DATABASE {0} IS {3};\nDROP DATABASE IF EXISTS {1} WITH (FORCE);\nALTER DATABASE {0} RENAME TO {1};\n"
                .format(ident(target + "_making"), ident(target), OWNER, literal(COMMENT)))


def restore(server, source, target):
    server.pipe(source, target)
    server.psql(target, """ALTER SCHEMA public RENAME TO nest;
        CREATE SCHEMA public AUTHORIZATION pg_database_owner;
        GRANT USAGE ON SCHEMA public TO PUBLIC;""")


def migrate(command, target, show):
    address = os.environ.get("MIGRATE_URL")
    if not address:
        raise Stop("MIGRATE_URL is not set")
    parts = urlsplit(address)
    env = dict(os.environ, DATABASE_URL=parts._replace(path="/" + target).geturl())
    done = subprocess.run(shlex.split(command), env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if done.returncode:
        text = done.stdout.decode(errors="replace")[-2000:] if show else ", ".join(
            re.findall(r'constraint \\?"(\w+)', done.stdout.decode(errors="replace")))
        text = text.replace(address, "...").replace(parts.password or address, "...")
        raise Stop("the migrate command ended with {}: {}".format(done.returncode, text))


def catalog(server, target, schema):
    found = server.json(target, CATALOG_SQL.replace("'public'", literal(schema)))
    tables = OrderedDict()
    for column in found["columns"]:
        column["type"] = re.sub(r'^(nest|public)\.', "", column["type"])
        tables.setdefault(column["t"], OrderedDict())[column["c"]] = column
    parents = {}
    for constraint in found["constraints"]:
        if constraint["kind"] == "f":
            parent = re.search(r'REFERENCES (?:\w+\.)?"?(\w+)"?\(', constraint["def"]).group(1)
            parents.setdefault(constraint["t"], set()).add(parent)
    return tables, set(found["enums"]), parents


def by_parent(tables, parents):
    done, open_tables = [], sorted(tables)
    while open_tables:
        ready = [t for t in open_tables if not (parents.get(t, set()) & set(open_tables)) - {t}]
        if not ready:
            raise Stop("foreign keys in a circle: {}".format(", ".join(open_tables)))
        done += ready
        open_tables = [t for t in open_tables if t not in ready]
    return done


def text_like(kind):
    return kind == "text" or kind.startswith("character varying")


def convert(column, old, new, enums):
    name, array = ident(column), old.endswith("[]")
    base = old[:-2] if array else old
    if base.strip('"') in enums:
        cast = "text[]" if array else "text"
        if text_like(new) and new.endswith("[]") == array:
            return name + "::" + cast, name + "::" + cast, name + "::" + cast
    elif old == new:
        return name, name, name
    elif text_like(old) and text_like(new) and not array and not new.endswith("[]"):
        return name, name + "::text", name + "::text"
    elif re.match(r"timestamp(\(\d\))? without", old) and new == "timestamp with time zone":
        utc = name + " AT TIME ZONE 'UTC'"
        return utc, name, utc
    elif re.match(r"numeric\(\d+,2\)$", old) and new == "bigint":
        return name, name, name + "::numeric"
    return None


class Plan:
    def __init__(self, old, enums, new, parents, starting, rules):
        self.problems, self.skipped = [], []
        self.tables, self.columns, self.checks = [], {}, {}
        self.rules, self.old, self.new = rules, old, new
        self.values = rules.get("values", {})
        self.skip_tables, self.skip_columns = rules.get("skipTables", {}), rules.get("skipColumns", {})
        self.defaults, self.new_tables = rules.get("defaults", {}), rules.get("newTables", {})
        self.keys, self.keep = rules.get("startKeys", {}), rules.get("keepStart", [])
        for table in old:
            if table == "_prisma_migrations":
                continue
            if table in self.skip_tables:
                self.skipped.append((table, "true", table, self.skip_tables[table]))
            elif table not in new:
                self.problems.append("old table {} has no place".format(table))
            else:
                self.tables.append(table)
                self.table(table, enums)
        self.problems += ["new table {} has no entry in newTables".format(t) for t in new
                          if t not in old and t not in self.new_tables and t != "_sqlx_migrations"]
        self.unused_rules()
        self.start = [t for t in self.tables if starting.get(t)]
        self.problems += ["{} has starting rows and is not in startKeys".format(t) for t in self.start if t not in self.keys]
        self.problems += ["{} is in keepStart without a key".format(t) for t in self.keep if not self.keys.get(t)]
        self.tables = by_parent(self.tables, parents)

    def table(self, table, enums):
        old, new = self.old[table], self.new[table]
        self.columns[table], self.checks[table] = [], []
        placed = set()
        for column in new:
            name = table + "." + column
            if name in self.values:
                rule = self.values[name]
                self.columns[table].append((column, rule["copy"]))
                for was, back in rule["back"].items():
                    placed.add(was)
                    self.checks[table].append((ident(was), back))
            elif column in old:
                placed.add(column)
                found = convert(column, old[column]["type"], new[column]["type"], enums)
                if not found:
                    self.problems.append("{}: no rule for {} to {}".format(name, old[column]["type"], new[column]["type"]))
                    continue
                self.columns[table].append((column, found[0]))
                self.checks[table].append(found[1:])
            elif name not in self.defaults:
                self.problems.append("new column {} has no source".format(name))
        for column in old:
            name = table + "." + column
            if name in self.skip_columns:
                self.skipped.append((table, ident(column) + " IS NOT NULL", name, self.skip_columns[name]))
            elif column not in placed:
                self.problems.append("old column {} has no place".format(name))

    def unused_rules(self):
        def columns(tables):
            return {t + "." + c for t in tables for c in tables[t]}

        old, new = columns(self.old), columns(self.new)
        for section, names, known in (
                ("skipTables", self.skip_tables, set(self.old)), ("skipColumns", self.skip_columns, old),
                ("values", self.values, new), ("defaults", self.defaults, new - old),
                ("newTables", self.new_tables, set(self.new) - set(self.old)),
                ("startKeys", self.keys, set(self.new)), ("keepStart", self.keep, set(self.new))):
            self.problems += ["{} names {}, which does not exist".format(section, n) for n in names if n not in known]

    def key(self, table, schema):
        return "({})".format(self.keys[table]).replace("{schema}", schema)

    def copy_sql(self, after):
        lines = ["BEGIN;"]
        lines += ["DELETE FROM public.{};".format(ident(t)) for t in reversed(self.tables)]
        for t in self.tables:
            lines.append("INSERT INTO public.{} ({}) SELECT {} FROM nest.{};".format(
                ident(t), ", ".join(ident(c) for c, _ in self.columns[t]),
                ", ".join(sql for _, sql in self.columns[t]), ident(t)))
        for t in self.start:
            lines.append("CREATE TABLE start.{} AS SELECT r.* FROM start.{} r WHERE {};".format(
                ident("kept " + t), ident(t),
                "NOT EXISTS (SELECT 1 FROM public.{} p WHERE {} = {})".format(
                    ident(t), self.outer_key(t, "public", "p"), self.outer_key(t, "start", "r"))
                if t in self.keep else "false"))
        for t in self.tables:
            if t in self.start and t in self.keep:
                lines.append("INSERT INTO public.{0} SELECT * FROM start.{1};".format(ident(t), ident("kept " + t)))
        lines += [after, "COMMIT;"]
        return "\n".join(lines)

    def outer_key(self, table, schema, alias):
        return "(SELECT {} FROM (SELECT {}.*) r)".format(self.key(table, schema), alias)

    def compare_sql(self):
        parts = []
        for t in self.tables:
            old = "SELECT {} FROM nest.{}".format(", ".join(a for a, _ in self.checks[t]), ident(t))
            columns = ", ".join(b for _, b in self.checks[t])
            new = "SELECT {} FROM public.{}".format(columns, ident(t))
            if t in self.start:
                new = "({} EXCEPT ALL SELECT {} FROM start.{})".format(new, columns, ident("kept " + t))
            parts.append(
                "SELECT {}, (SELECT count(*) FROM nest.{}), (SELECT count(*) FROM public.{}), {}, "
                "(SELECT count(*) FROM ({} EXCEPT ALL {}) x), (SELECT count(*) FROM ({} EXCEPT ALL {}) x)".format(
                    literal(t), ident(t), ident(t),
                    "(SELECT count(*) FROM start.{})".format(ident("kept " + t)) if t in self.start else "0",
                    old, new, new, old))
        return "\nUNION ALL\n".join(parts) + ";"


def start_rows(server, target, plan):
    found = OrderedDict()
    for t in plan.start:
        if not plan.keys[t]:
            number, filled = server.read(target, "SELECT count(*), EXISTS (SELECT 1 FROM nest.{0}) FROM start.{0};".format(ident(t)))[0]
            reason = "there is no key to compare them with" if filled == "t" else "the old table is empty"
            found[t] = {"putBack": [], "missing": ["{} rows, {}".format(number, reason)]}
            continue
        rows = server.read(target, "SELECT 'putBack', {0} FROM start.{1} r UNION ALL "
                           "SELECT 'missing', {0} FROM start.{2} r WHERE NOT EXISTS (SELECT 1 FROM public.{2} p WHERE {3} = {4}) "
                           "ORDER BY 1, 2;".format(plan.key(t, "start"), ident("kept " + t), ident(t),
                                                   plan.outer_key(t, "public", "p"), plan.outer_key(t, "start", "r")))
        found[t] = {what: [key for kind, key in rows if kind == what] for what in ("putBack", "missing")}
    return OrderedDict((t, rows) for t, rows in found.items() if rows["putBack"] or rows["missing"])


def counts(server, target, tables):
    rows = server.read(target, " UNION ALL ".join(
        "SELECT {}, count(*) FROM public.{}".format(literal(t), ident(t)) for t in tables) + ";") if tables else []
    return {table: int(number) for table, number in rows}


def totals(server, target, sql):
    old, new = (dict(server.read(target, "SET search_path = {};\n{}".format(schema, sql))) for schema in ("nest", "public"))
    wrong = sorted(label for label in set(old) | set(new) if old.get(label) != new.get(label))
    if wrong:
        raise Stop("the totals differ: " + ", ".join(wrong))
    return new


def copy(args, server, rules, report):
    print("{}: check migrations and rows".format(args.database), flush=True)
    check_migrations(server, args.source, rules["migrations"])
    report["notes"] = check_rows(server, args.source, (args.files / "queries" / (args.database + ".sql")).read_text())
    for text in report["notes"]:
        print("note: " + text, flush=True)
    if args.check:
        return
    print("{}: restore the old schema".format(args.database), flush=True)
    create_target(server, args.source, args.target)
    restore(server, args.source, args.target)
    migrate(args.migrate, args.target, True)

    old, enums, _ = catalog(server, args.target, "nest")
    new, _, parents = catalog(server, args.target, "public")
    plan = Plan(old, enums, new, parents, counts(server, args.target, [t for t in old if t in new]), rules)
    if plan.problems:
        raise Stop("\n".join(plan.problems))
    if plan.skipped:
        rows = server.read(args.target, " UNION ALL ".join("SELECT {}, count(*) FROM nest.{} WHERE {}".format(
            literal(name), ident(table), where) for table, where, name, _ in plan.skipped) + ";")
        reasons = {name: reason for _, _, name, reason in plan.skipped}
        report["skipped"] = {name: {"rows": int(number), "reason": reasons[name]} for name, number in rows}

    print("{}: copy {} tables".format(args.database, len(plan.tables)), flush=True)
    server.psql(args.target, "CREATE SCHEMA start;\n" + "\n".join(
        "CREATE TABLE start.{0} AS TABLE public.{0};".format(ident(t)) for t in plan.start))
    after = args.files / "after" / (args.database + ".sql")
    server.psql(args.target, plan.copy_sql(after.read_text() if after.exists() else ""))

    print("{}: compare".format(args.database), flush=True)
    for t, before, after, kept, missing, extra in server.read(args.target, plan.compare_sql()):
        report["tables"][t] = {"before": int(before), "after": int(after), "putBack": int(kept), "added": 0,
                               "missing": int(missing), "extra": int(extra)}
    wrong = ["{}: {} rows of the old side and {} rows of the new side have no equal row".format(
        t, n["missing"], n["extra"]) for t, n in sorted(report["tables"].items()) if n["missing"] or n["extra"]]
    if wrong:
        raise Stop("\n".join(wrong))
    report["totals"] = totals(server, args.target, (args.files / "totals" / (args.database + ".sql")).read_text())

    migrate(args.migrate, args.target, False)
    for t, number in counts(server, args.target, plan.tables).items():
        report["tables"][t]["added"] = number - report["tables"][t]["after"]
        report["tables"][t]["after"] = number
    fewer = ["{}: {} rows less after the second migrate".format(t, -n["added"])
             for t, n in sorted(report["tables"].items()) if n["added"] < 0]
    if fewer:
        raise Stop("\n".join(fewer))
    report["startRows"] = start_rows(server, args.target, plan)
    server.psql(args.target, "SET client_min_messages = warning;\nDROP SCHEMA nest CASCADE;\nDROP SCHEMA start CASCADE;\nVACUUM ANALYZE;")


def main():
    ap = argparse.ArgumentParser(description="Copy one NestJS database into a new Rust database and compare every row")
    ap.add_argument("--database", required=True, choices=DATABASES)
    ap.add_argument("--source", required=True)
    ap.add_argument("--target", required=True)
    ap.add_argument("--pg", required=True, help="command before psql, pg_dump and pg_restore")
    ap.add_argument("--migrate", required=True, help="reads DATABASE_URL, made from MIGRATE_URL")
    ap.add_argument("--check", action="store_true", help="stop after the migrations and the queries, create nothing")
    ap.add_argument("--report", type=Path)
    ap.add_argument("--files", type=Path, default=Path(__file__).resolve().parent)
    args = ap.parse_args()

    begin = time.time()
    report = {"database": args.database, "ok": False, "tables": {}, "skipped": {}, "startRows": {}, "notes": [], "totals": {}}
    try:
        rules = json.loads((args.files / "rules.json").read_text())[args.database]
        copy(args, Server(args.pg), rules, report)
        report["ok"] = True
    except Stop as stop:
        report["problem"] = str(stop)
        print("{}: STOPPED\n{}".format(args.database, stop), flush=True)
    finally:
        report["seconds"] = round(time.time() - begin, 1)
        if args.report:
            args.report.write_text(json.dumps(report, indent=2) + "\n")
    if not report["ok"]:
        sys.exit(1)
    if args.check:
        print("{}: no row is refused".format(args.database))
        return
    rows = sum(t["before"] for t in report["tables"].values())
    print("{}: ok, {} tables, {} rows, 0 differences, {} s".format(
        args.database, len(report["tables"]), rows, report["seconds"]), flush=True)


if __name__ == "__main__":
    main()
