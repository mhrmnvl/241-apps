#!/usr/bin/env python3
import argparse
import json
import os
import re
import subprocess
import sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

DATABASES = (
    "academic admission assessment correspondence exam finance "
    "hr identity inventory portal presence student"
).split()
PG_USER = "mts241"
PRODUCTION = "deploy-2026-12-16-5511faf"
TEMPORARY = ("cmp_", "movetest_")
GENERATED = "WITH generated AS ("
LAST_MIGRATION = {"academic": 2, "assessment": 5, "identity": 5}
RENAMED = {("identity", "users"): {"username": "identifier"}}

CATALOG_SQL = """
SELECT json_build_object(
 'columns', (SELECT coalesce(json_agg(json_build_object(
      't', c.relname, 'c', a.attname, 'type', format_type(a.atttypid, a.atttypmod),
      'notnull', a.attnotnull, 'default', pg_get_expr(d.adbin, d.adrelid),
      'generated', a.attgenerated::text, 'identity', a.attidentity::text
    ) ORDER BY c.relname, a.attnum), '[]')
    FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
    LEFT JOIN pg_attrdef d ON d.adrelid = c.oid AND d.adnum = a.attnum
    WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r','p')
      AND a.attnum > 0 AND NOT a.attisdropped),
 'enums', (SELECT coalesce(json_object_agg(typname, labels), '{}') FROM (
      SELECT t.typname, json_agg(e.enumlabel ORDER BY e.enumsortorder) labels
      FROM pg_type t JOIN pg_enum e ON e.enumtypid = t.oid GROUP BY 1) x),
 'constraints', (SELECT coalesce(json_agg(json_build_object(
      't', c.relname, 'name', k.conname, 'kind', k.contype::text,
      'def', pg_get_constraintdef(k.oid, true),
      'cols', (SELECT json_agg(a.attname ORDER BY a.attnum) FROM pg_attribute a
               WHERE a.attrelid = k.conrelid AND a.attnum = ANY (k.conkey))
    ) ORDER BY c.relname, k.conname), '[]')
    FROM pg_constraint k JOIN pg_class c ON c.oid = k.conrelid
    WHERE k.connamespace = 'public'::regnamespace),
 'indexes', (SELECT coalesce(json_agg(json_build_object(
      't', c.relname, 'name', i.relname, 'unique', x.indisunique, 'primary', x.indisprimary,
      'def', pg_get_indexdef(i.oid),
      'keys', (SELECT json_agg(pg_get_indexdef(i.oid, n, true) ORDER BY n) FROM generate_series(1, x.indnkeyatts) n),
      'where', pg_get_expr(x.indpred, x.indrelid, true), 'nulls_equal', x.indnullsnotdistinct) ORDER BY c.relname, i.relname), '[]')
    FROM pg_index x JOIN pg_class i ON i.oid = x.indexrelid JOIN pg_class c ON c.oid = x.indrelid
    WHERE c.relnamespace = 'public'::regnamespace),
 'others', (SELECT coalesce(json_agg(o ORDER BY o), '[]') FROM (
      SELECT 'function ' || p.oid::regprocedure::text o FROM pg_proc p
        WHERE p.pronamespace = 'public'::regnamespace
      UNION ALL SELECT 'trigger ' || c.relname || '.' || g.tgname FROM pg_trigger g
        JOIN pg_class c ON c.oid = g.tgrelid WHERE NOT g.tgisinternal
      UNION ALL SELECT 'view ' || relname FROM pg_class
        WHERE relnamespace = 'public'::regnamespace AND relkind IN ('v','m')
      UNION ALL SELECT 'sequence ' || relname FROM pg_class
        WHERE relnamespace = 'public'::regnamespace AND relkind = 'S'
      UNION ALL SELECT 'extension ' || extname FROM pg_extension WHERE extname <> 'plpgsql') s)
)
"""


def run(cmd, stdin=None):
    done = subprocess.run(cmd, input=stdin, stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True)
    if done.returncode:
        raise RuntimeError(f"{' '.join(cmd[:8])}\n{done.stderr.strip()[-3000:]}")
    return done.stdout


class Postgres:
    def __init__(self, container):
        self.container = container

    def psql(self, db, sql, readonly=False):
        env = ["-e", "PGOPTIONS=-c default_transaction_read_only=on"] if readonly else []
        return run(
            ["docker", "exec", "-i", *env, self.container, "psql", "-U", PG_USER, "-d", db,
             "-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1"], sql)

    def create(self, name):
        assert name.startswith(TEMPORARY), name
        self.psql("postgres", f'CREATE DATABASE "{name}" TEMPLATE template0;')

    def drop(self, names):
        for name in names:
            assert name.startswith(TEMPORARY), name
            self.psql("postgres", f'DROP DATABASE IF EXISTS "{name}" WITH (FORCE);')


def migrations(repo, ref, folder, pattern):
    names = run(["git", "-C", str(repo), "ls-tree", "-r", "--name-only", ref, "--", folder])
    paths = sorted(p for p in names.splitlines() if re.search(pattern, p))
    if not paths:
        raise RuntimeError(f"no migrations in {repo} {ref}:{folder}")
    return [(p, run(["git", "-C", str(repo), "show", f"{ref}:{p}"])) for p in paths]


def move_migrations(services, db):
    folder = services / ({"hr": "employee"}.get(db, db) + "-service") / "migrations"
    return [path for path in sorted(folder.glob("*.sql")) if int(path.name[:4]) <= LAST_MIGRATION.get(db, 1)]


def apply(pg, db, files):
    pg.create(db)
    pg.psql(db, "".join(f"\\warn {path}\nBEGIN;\n{sql}\n;COMMIT;\n" for path, sql in files))


def load(pg, db):
    cat = json.loads(pg.psql(db, CATALOG_SQL))
    tables = defaultdict(dict)
    for col in cat["columns"]:
        tables[col["t"]][col["c"]] = col
    cat["tables"] = dict(tables)
    counts = " UNION ALL ".join(f"SELECT '{t}' t, count(*) n FROM \"{t}\"" for t in tables)
    cat["rows"] = json.loads(pg.psql(db, f"SELECT json_object_agg(t, n) FROM ({counts}) x"))
    return cat


def norm(sql):
    sql = re.sub(r"::(?:character varying|text|bpchar)(?:\(\d+\))?(?:\[\])?", "", sql or "")
    sql = re.sub(r'::"?\w+"?(?:\[\])?', "", sql)
    sql = sql.replace("public.", "").replace('"', "").replace("CURRENT_TIMESTAMP", "now()")
    sql = re.sub(r"\((\w+)\) (=|<>|IS)", r"\1 \2", sql).replace("(ARRAY[])", "ARRAY[]")
    sql = re.sub(r"\(\((\w+)\)\)", r"(\1)", sql)
    return re.sub(r"\s+", " ", sql).strip()


def allowed_values(cat, table, column):
    base = cat["tables"][table][column]["type"].replace("[]", "").strip('"')
    if base in cat["enums"]:
        return set(cat["enums"][base])
    for con in cat["constraints"]:
        if con["t"] == table and con["kind"] == "c" and con["cols"] == [column]:
            found = re.search(rf"\b{column}\b\)?(?:::text)? (?:= ANY|<@) \(?\(?ARRAY\[(.*?)\]", con["def"])
            if found:
                return set(re.findall(r"'((?:[^']|'')*)'", found.group(1)))
    return None


def index_key(ix):
    return norm(re.sub(r"^CREATE (UNIQUE )?INDEX \S+ ON (ONLY )?", r"\1", ix["def"]))


def text_like(kind):
    return kind == "text" or kind.startswith("character")


def compare(old, new):
    out = defaultdict(list)
    both = sorted(old["tables"].keys() & new["tables"].keys())
    for t in sorted(old["tables"].keys() - new["tables"].keys()):
        out["Tables only in NestJS"].append(f"`{t}` ({', '.join(old['tables'][t])})")
    for t in sorted(new["tables"].keys() - old["tables"].keys()):
        out["Tables only in Rust"].append(f"`{t}` ({', '.join(new['tables'][t])})")

    types, defaults = defaultdict(list), defaultdict(list)
    for t in both:
        o, n = old["tables"][t], new["tables"][t]
        for c in [c for c in o if c not in n]:
            must = "NOT NULL" if o[c]["notnull"] else "NULL"
            out["Columns only in NestJS"].append(f"`{t}.{c}` {o[c]['type']} {must}")
        for c in [c for c in n if c not in o]:
            must = "NOT NULL" if n[c]["notnull"] else "NULL"
            dflt = f" DEFAULT {norm(n[c]['default'])}" if n[c]["default"] else ""
            stop = " **no default: old rows need a value**" if n[c]["notnull"] and not dflt else ""
            out["Columns only in Rust"].append(f"`{t}.{c}` {n[c]['type']} {must}{dflt}{stop}")
        for c in [c for c in o if c in n]:
            ot, nt = o[c]["type"], n[c]["type"]
            if ot != nt:
                types[(ot.strip('"') if ot.strip('"[]') not in old["enums"] else "enum" + ot[len(ot.rstrip("[]")):], nt)].append(f"{t}.{c}")
            ov, nv = allowed_values(old, t, c), allowed_values(new, t, c)
            if ov != nv:
                if ov is None and nv is not None:
                    out["Allowed values"].append(f"`{t}.{c}` free text before, now only {sorted(nv)}")
                elif nv is None and ov is not None:
                    out["Allowed values"].append(f"`{t}.{c}` was limited to {sorted(ov)}, now free")
                elif ov is not None and nv is not None:
                    lost, added = sorted(ov - nv), sorted(nv - ov)
                    out["Allowed values"].append(
                        f"`{t}.{c}`" + (f" **rejected: {lost}**" if lost else "") + (f" new: {added}" if added else ""))
            if o[c]["notnull"] != n[c]["notnull"]:
                word = "NULL to **NOT NULL**" if n[c]["notnull"] else "NOT NULL to NULL"
                out["Null rules"].append(f"`{t}.{c}` {word}")
            od, nd = norm(o[c]["default"]), norm(n[c]["default"])
            if od != nd:
                defaults[(od or "none", nd or "none")].append(f"{t}.{c}")
            if (o[c]["generated"], o[c]["identity"]) != (n[c]["generated"], n[c]["identity"]):
                out["Generated or identity"].append(f"`{t}.{c}`")
    for title, groups in (("Types", types), ("Defaults", defaults)):
        for (a, b), cols in sorted(groups.items()):
            out[title].append(f"{a} to {b} ({len(cols)}): " + ", ".join(f"`{c}`" for c in cols))

    changed_fks = defaultdict(list)
    for t in both:
        for kind, title in (("c", "CHECK"), ("f", "Foreign keys"), ("x", "Exclusion")):
            ok = {norm(k["def"]): k for k in old["constraints"] if k["t"] == t and k["kind"] == kind}
            nk = {norm(k["def"]): k for k in new["constraints"] if k["t"] == t and k["kind"] == kind}
            if kind == "f":
                target = lambda d: re.split(r" ON (?:UPDATE|DELETE) ", d)[0]
                rules = lambda d: d[len(target(d)):].strip() or "no action"
                was, now = {target(d): d for d in ok.keys() - nk.keys()}, {target(d): d for d in nk.keys() - ok.keys()}
                for key in sorted(was.keys() & now.keys()):
                    a, b = was[key], now[key]
                    changed_fks[(rules(a), rules(b))].append(f"`{t}` {key.replace('FOREIGN KEY ', '', 1)}")
                    del ok[a], nk[b]
            for d in sorted(ok.keys() - nk.keys()):
                out[f"{title} only in NestJS"].append(f"`{t}` `{ok[d]['def']}`")
            for d in sorted(nk.keys() - ok.keys()):
                cols = nk[d]["cols"] or []
                if kind == "c" and len(cols) == 1 and cols[0] in old["tables"][t] \
                        and re.search(r"= ANY|<@", nk[d]["def"]) and allowed_values(new, t, cols[0]) is not None:
                    continue
                out[f"{title} only in Rust"].append(f"`{t}` `{nk[d]['def']}`")
        for uniq, title in ((True, "Unique rules"), (False, "Plain indexes")):
            oi = {index_key(i): i for i in old["indexes"] if i["t"] == t and i["unique"] == uniq}
            ni = {index_key(i): i for i in new["indexes"] if i["t"] == t and i["unique"] == uniq}
            for d in sorted(oi.keys() - ni.keys()):
                out[f"{title} only in NestJS"].append(f"`{d}`")
            for d in sorted(ni.keys() - oi.keys()):
                out[f"{title} only in Rust"].append(f"`{d}`")

    for (a, b), keys in sorted(changed_fks.items()):
        out["Foreign key rules changed"].append(f"{a} to {b} ({len(keys)}): " + "; ".join(keys))
    for o in sorted(set(old["others"]) - set(new["others"])):
        out["Other objects only in NestJS"].append(f"`{o}`")
    for o in sorted(set(new["others"]) - set(old["others"])):
        out["Other objects only in Rust"].append(f"`{o}`")
    for t in sorted(old["tables"].keys() | new["tables"].keys()):
        a, b = old["rows"].get(t), new["rows"].get(t)
        if a or b:
            out["Rows inserted by the migrations"].append(f"`{t}` NestJS {a if a is not None else 'no table'}, Rust {b if b is not None else 'no table'}")
    return out


def production_query(db, old, new):
    found, skipped = [], []

    def rows(kind, table, rule, where, source=None):
        ident = "id::text" if "id" in old["tables"][table] else "ctid::text"
        label = rule.replace("'", "''")
        source = source.format(ident=ident) if source else f'(SELECT {ident} AS row_id FROM "{table}" WHERE {where}) x'
        found.append(f"  SELECT '{kind}' AS kind, '{label}' AS query, '{table}' AS \"table\", row_id FROM {source}")

    for t in sorted(old["tables"]):
        if t not in new["tables"]:
            continue
        o, n = old["tables"][t], new["tables"][t]
        names = RENAMED.get((db, t), {})

        def as_old(sql):
            for now, was in names.items():
                sql = re.sub(rf"\b{now}\b", was, sql)
            return sql

        for c in o:
            if c not in n:
                continue
            if n[c]["notnull"] and not o[c]["notnull"]:
                rows("rejected", t, f"{c} is NOT NULL", f'"{c}" IS NULL')
            if o[c]["type"].startswith("numeric") and n[c]["type"] == "bigint":
                rows("rounded", t, f"{c} is a whole number", f'"{c}" <> trunc("{c}")')
            size = re.fullmatch(r"character varying\((\d+)\)", n[c]["type"])
            was = re.fullmatch(r"character varying\((\d+)\)", o[c]["type"])
            if size and (o[c]["type"] == "text" or (was and int(was[1]) > int(size[1]))):
                rows("rejected", t, f"{c} has at most {size[1]} characters", f'length("{c}") > {size[1]}')

        known = {norm(k["def"]) for k in old["constraints"] if k["t"] == t}
        for k in (k for k in new["constraints"] if k["t"] == t and norm(k["def"]) not in known):
            cols = [names.get(c, c) for c in k["cols"] or []]
            text = re.sub(r"\s+", " ", as_old(k["def"]))
            if any(c not in o for c in cols):
                skipped.append(f"{t}: {text} (column is new)")
            elif k["kind"] == "c":
                a, b = (allowed_values(x, t, k["cols"][0]) if len(cols) == 1 else None for x in (old, new))
                if not (a and b and a <= b and re.search(r"= ANY|<@", k["def"])):
                    rows("rejected", t, norm(text), f"({re.sub('^CHECK ', '', text)}) IS FALSE")
            elif k["kind"] == "f":
                parent, key = re.search(r"REFERENCES (\w+)\((\w+)\)", k["def"]).groups()
                same = any(x["kind"] == "f" and x["t"] == t and x["cols"] == k["cols"]
                           and f"REFERENCES {parent}({key})" in x["def"] for x in old["constraints"])
                if not same:
                    c = cols[0]
                    rows("rejected", t, f"{c} exists in {parent}",
                         f'"{c}" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "{parent}" p WHERE p."{key}" = "{t}"."{c}")')

        known = {index_key(i) for i in old["indexes"] if i["t"] == t and i["unique"]}
        for i in (i for i in new["indexes"] if i["t"] == t and i["unique"] and norm(as_old(index_key(i))) not in known):
            keys = [as_old(k) for k in i["keys"]]
            where = [as_old(i["where"])] if i["where"] else []
            text = f"unique ({', '.join(norm(k) for k in keys)})" + (f" where {norm(where[0])}" if where else "")
            if not i["nulls_equal"]:
                where += [f"({k}) IS NOT NULL" for k in keys]
            inner = f'SELECT {{ident}} AS row_id, count(*) OVER (PARTITION BY {", ".join(keys)}) AS n FROM "{t}"'
            rows("rejected", t, text, None, f"({inner} WHERE {' AND '.join(where) or 'true'}) x WHERE n > 1")

    return (GENERATED + "\n" + "\n  UNION ALL\n".join(found) + "\n)\n"
            'SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;\n'), skipped


def replace_generated(text, made):
    return text.split(GENERATED)[0] + made


SECTIONS = [
    "Tables only in NestJS", "Tables only in Rust", "Columns only in NestJS", "Columns only in Rust",
    "Types", "Allowed values", "Null rules", "Defaults", "Generated or identity",
    "CHECK only in NestJS", "CHECK only in Rust", "Foreign keys only in NestJS", "Foreign keys only in Rust",
    "Foreign key rules changed",
    "Exclusion only in NestJS", "Exclusion only in Rust", "Unique rules only in NestJS",
    "Unique rules only in Rust", "Plain indexes only in NestJS", "Plain indexes only in Rust",
    "Other objects only in NestJS", "Other objects only in Rust", "Rows inserted by the migrations",
]


def render(db, old, new, diff):
    unknown = diff.keys() - set(SECTIONS)
    assert not unknown, unknown
    lines = [f"### Generated: {db}", "",
             f"{len(old['tables'])} tables in NestJS, {len(new['tables'])} in Rust.", ""]
    for name in SECTIONS:
        if diff.get(name):
            lines += [f"**{name}** ({len(diff[name])})", "", *("- " + re.sub(r"\s+", " ", i) for i in diff[name]), ""]
    return "\n".join(lines)


def main():
    here = Path(__file__).resolve()
    ap = argparse.ArgumentParser(description="Compare the NestJS and Rust schemas of the 12 shared databases")
    ap.add_argument("--old-repo", type=Path, default=Path.home() / "projects/241-apps")
    ap.add_argument("--old-ref", default=PRODUCTION)
    ap.add_argument("--new-repo", type=Path, default=here.parents[2])
    ap.add_argument("--new-ref", default="HEAD")
    ap.add_argument("--container", default="241-apps-postgres-1")
    ap.add_argument("--only", nargs="+", choices=DATABASES, default=DATABASES)
    ap.add_argument("--write-queries", type=Path, metavar="FOLDER")
    args = ap.parse_args()

    pg = Postgres(args.container)

    def rev(repo, ref):
        return run(["git", "-C", str(repo), "rev-parse", "--short=8", ref + "^{commit}"]).strip()

    print(f"NestJS `{rev(args.old_repo, args.old_ref)}`, Rust `{rev(args.new_repo, args.new_ref)}`.\n")

    def one(db):
        names = [f"cmp_{os.getpid()}_{db}_{side}" for side in ("old", "new")]
        try:
            apply(pg, names[0], migrations(args.old_repo, args.old_ref, f"services/{db}-service/prisma/migrations", r"/migration\.sql$"))
            apply(pg, names[1], migrations(args.new_repo, args.new_ref, f"services/{db}-service/migrations", r"\.sql$"))
            old, new = load(pg, names[0]), load(pg, names[1])
            if not args.write_queries:
                return render(db, old, new, compare(old, new))
            made, skipped = production_query(db, old, new)
            path = args.write_queries / f"{db}.sql"
            path.write_text(replace_generated(path.read_text() if path.exists() else "", made))
            return "".join(f"{db}: not checked: {rule}\n" for rule in skipped) + f"{db}: written"
        finally:
            pg.drop(names)

    with ThreadPoolExecutor(max_workers=2) as pool:
        for report in pool.map(one, args.only):
            print(report)


if __name__ == "__main__":
    main()
