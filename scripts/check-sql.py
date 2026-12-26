#!/usr/bin/env python3
import concurrent.futures
import os
import pathlib
import re
import shutil
import subprocess
import sys

DATABASE_URL = os.environ.get("DATABASE_URL", "postgresql://mts241:mts241@127.0.0.1:5433/postgres")
CALL_RE = re.compile(
    r"\b(?:query|query_as|query_scalar)(?:_with)?\s*(?:::<[^;{]*?>)?\s*\(\s*(?:(?:sqlx::)?AssertSqlSafe\(\s*)?"
)
CONST_RE = re.compile(r"\bconst (\w+): (?:&(?:'static )?str|[iu]\d+|[iu]size)\s*=\s*")
NUMBER_RE = re.compile(r"[\d_]+")
NAME_RE = re.compile(r"&?(\w+)\s*[,)]")
FORMAT_RE = re.compile(r"(?:(?:sqlx::)?AssertSqlSafe\(\s*)?format!\(\s*")
HOLE_RE = re.compile(r"\{\{|\}\}|\{(\w*)\}")
ERROR_RE = re.compile(r"ERROR:\s+(\w{5}): (.*)")
TYPE_COMES_FROM_BIND = {"42P08", "42P18"}
COMMANDS = ("SELECT", "INSERT", "UPDATE", "DELETE", "WITH", "MERGE", "VALUES")


def read_literal(source: str, start: int) -> tuple[str, int] | None:
    raw = re.match(r'r(#*)"', source[start:])
    if raw:
        begin = start + raw.end()
        end = source.index('"' + raw[1], begin)
        return source[begin:end], end + 1 + len(raw[1])
    if source[start : start + 1] != '"':
        return None
    text = []
    i = start + 1
    while source[i] != '"':
        if source[i] != "\\":
            text.append(source[i])
            i += 1
        elif source[i + 1] == "\n":
            i += 2
            while source[i].isspace():
                i += 1
        else:
            text.append({"n": "\n", "t": "\t"}.get(source[i + 1], source[i + 1]))
            i += 2
    return "".join(text), i + 1


def find_consts(source: str) -> dict[str, str]:
    consts = {}
    for match in CONST_RE.finditer(source):
        literal = read_literal(source, match.end())
        number = NUMBER_RE.match(source, match.end())
        if literal:
            consts[match[1]] = literal[0]
        elif number:
            consts[match[1]] = number[0].replace("_", "")
    return consts


def fill_holes(source: str, start: int, consts: dict[str, str]) -> str | None:
    literal = read_literal(source, start)
    if literal is None:
        return None
    text, end = literal
    arguments = iter(re.findall(r"\s*,\s*(\w+)", source[end : source.index(")", end)]))
    missing = False

    def fill(match: re.Match) -> str:
        nonlocal missing
        if match[0] in ("{{", "}}"):
            return match[0][0]
        value = consts.get(match[1] or next(arguments, ""))
        missing = missing or value is None
        return value or ""

    filled = HOLE_RE.sub(fill, text)
    return None if missing or "{" in HOLE_RE.sub("", text) else filled


def read_query(source: str, start: int, consts: dict[str, str]) -> str | None:
    literal = read_literal(source, start)
    if literal:
        return literal[0]
    written = FORMAT_RE.match(source, start)
    if written:
        return fill_holes(source, written.end(), consts)
    name = NAME_RE.match(source, start)
    if name is None:
        return None
    if name[1] in consts:
        return consts[name[1]]
    function = max(source.rfind("\nfn ", 0, start), source.rfind(" fn ", 0, start), 0)
    lets = list(re.finditer(rf"\blet {name[1]}(?:: &str)? =\s*", source[function:start]))
    if len(lets) != 1:
        return None
    begin = function + lets[0].end()
    literal = read_literal(source, begin)
    if literal:
        return literal[0]
    written = FORMAT_RE.match(source, begin)
    return fill_holes(source, written.end(), consts) if written else None


def find_queries(src: pathlib.Path) -> tuple[list[tuple[str, str]], int]:
    sources = {path: path.read_text(encoding="utf-8") for path in sorted(src.rglob("*.rs"))}
    shared: dict[str, str | None] = {}
    for source in sources.values():
        for name, value in find_consts(source).items():
            shared[name] = value if shared.get(name, value) == value else None
    known = {name: value for name, value in shared.items() if value is not None}
    queries, skipped = [], 0
    for path, source in sources.items():
        source = source.split("#[cfg(test)]")[0]
        consts = known | find_consts(source)
        for call in CALL_RE.finditer(source):
            if source[: call.start()].endswith("fn "):
                continue
            query = read_query(source, call.end(), consts)
            if query is None:
                skipped += 1
                continue
            if not query.lstrip().upper().startswith(COMMANDS):
                continue
            line = source.count("\n", 0, call.start()) + 1
            queries.append((f"{path.relative_to(src.parents[2])}:{line}", query))
    return queries, skipped


def psql(script: str) -> str:
    command = ["psql", DATABASE_URL]
    if shutil.which("psql") is None:
        command = ["docker", "run", "--rm", "-i", "--network", "host", "postgres:16-alpine", *command]
    result = subprocess.run([*command, "-qAtX"], input=script, capture_output=True, text=True, check=False)
    if result.returncode:
        raise RuntimeError(result.stderr[-500:])
    return result.stderr


def check_service(service: pathlib.Path) -> tuple[list[str], int, int]:
    queries, skipped = find_queries(service / "src")
    database = "sqlcheck_" + service.name.replace("-", "_")
    drop = f"DROP DATABASE IF EXISTS {database} WITH (FORCE);\n"
    migrations = [path.read_text(encoding="utf-8") for path in sorted(service.glob("migrations/*.sql"))]
    prepared = [
        f"\\warn @@{n}\nPREPARE q{n} AS {sql.strip().rstrip(';')}\n;\n" for n, (_, sql) in enumerate(queries)
    ]
    answers = psql(
        f"\\set VERBOSITY verbose\n\\set ON_ERROR_STOP on\n{drop}CREATE DATABASE {database};\n\\connect {database}\n"
        + "\n;\n".join(migrations)
        + "\n;\n\\set ON_ERROR_STOP off\n"
        + "".join(prepared)
        + f"\\connect postgres\n{drop}"
    )
    errors, place = [], ""
    for line in answers.splitlines():
        if line.startswith("@@"):
            place = queries[int(line[2:])][0]
        elif (error := ERROR_RE.search(line)) and error[1] not in TYPE_COMES_FROM_BIND:
            errors.append(f"{place}: {error[2]}")
    return errors, len(queries), skipped


def main() -> int:
    root = pathlib.Path(__file__).resolve().parent.parent
    errors, checked, skipped = [], 0, 0
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        results = list(pool.map(check_service, sorted((root / "services").glob("*-service"))))
    for found, count, left in results:
        errors += found
        checked += count
        skipped += left
    for error in errors:
        print(error, file=sys.stderr)
    print(f"sql: {checked} queries checked, {skipped} built while the program runs")
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
