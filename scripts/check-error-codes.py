#!/usr/bin/env python3
import json
import pathlib
import re
import sys
from collections import defaultdict
from typing import NamedTuple

CATALOG_DIR = "packages/web-shared/src/errors"
PLATFORM = "platform"
KINDS_WITHOUT_SENTENCE = {"unauthorized", "service_unavailable"}
KINDS_WITHOUT_STATUS = {"new", "not_found"}
SERVER_ERROR = "INTERNAL_SERVER_ERROR"
CODE_RE = re.compile(r"[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)*")
LITERAL_RE = re.compile(r'"((?:[^"\\]|\\.)*)"')
QUOTED_CODE_RE = re.compile(rf'"({CODE_RE.pattern})"')
CONST_RE = re.compile(r'\bconst ([A-Z][A-Z0-9_]*): &(?:\'static )?str\s*=\s*"([^"]*)"')
NAME_RE = re.compile(r"\b[A-Z][A-Z0-9_]+\b")
RAISE_RE = re.compile(
    r"\b(?:Refusal::(new)|AppError::(bad_request|unauthorized|forbidden|not_found|conflict"
    r"|payload_too_large|unprocessable|too_many_requests|service_unavailable))\("
)
REFUSED_RE = re.compile(r'\brefused: "([^"]*)"')
WITH_RE = re.compile(r'\s*\.with\(\s*"(\w+)"')
PLACEHOLDER_RE = re.compile(r"\{(\w+)(?::(\w+))?\}")


class Raised(NamedTuple):
    place: str
    kind: str
    code: str
    values: set[str]


def blank_test_code(source: str) -> str:
    out: list[str] = []
    skipping = False
    seen_open = False
    depth = 0
    for line in source.splitlines():
        if not skipping and line.strip() == "#[cfg(test)]":
            skipping, seen_open, depth = True, False, 0
            out.append("")
            continue
        if not skipping:
            out.append(line)
            continue
        out.append("")
        seen_open = seen_open or "{" in line
        depth += line.count("{") - line.count("}")
        if (seen_open and depth <= 0) or (not seen_open and line.strip().endswith(";")):
            skipping = False
    return "\n".join(out)


def closing_paren(source: str, start: int) -> int:
    depth = 1
    i = start
    while i < len(source):
        literal = LITERAL_RE.match(source, i)
        if literal is not None:
            i = literal.end()
            continue
        if source[i] == "(":
            depth += 1
        elif source[i] == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return i


def given_values(source: str, start: int) -> set[str]:
    values: set[str] = set()
    while (call := WITH_RE.match(source, start)) is not None:
        values.add(call[1])
        start = closing_paren(source, call.end()) + 1
    return values


def codes_in(argument: str, constants: dict[str, str]) -> list[str]:
    names = NAME_RE.findall(LITERAL_RE.sub("", argument))
    return LITERAL_RE.findall(argument) + [constants[n] for n in names if n in constants]


def raised_in(place: str, source: str, constants: dict[str, str]) -> list[Raised]:
    constants = constants | dict(CONST_RE.findall(source))
    found: list[Raised] = []
    for call in RAISE_RE.finditer(source):
        end = closing_paren(source, call.end())
        line = source.count("\n", 0, call.start()) + 1
        values = given_values(source, end + 1)
        for code in codes_in(source[call.end() : end], constants):
            found.append(Raised(f"{place}:{line}", call[1] or call[2], code, values))
    for refused in REFUSED_RE.finditer(source):
        line = source.count("\n", 0, refused.start()) + 1
        found.append(Raised(f"{place}:{line}", "conflict", refused[1], set()))
    return found


def read_sources(root: pathlib.Path, pattern: str) -> dict[str, str]:
    return {
        path.relative_to(root).as_posix(): blank_test_code(path.read_text(encoding="utf-8"))
        for path in sorted(root.glob(f"{pattern}/src/**/*.rs"))
    }


def check_raised(raised: Raised, name: str, catalog: dict[str, str]) -> list[str]:
    place, kind, code, values = raised
    if CODE_RE.fullmatch(code) is None:
        return [f'{place}: "{code}" must be a SCREAMING_SNAKE_CASE code']
    sentence = catalog.get(code)
    if sentence is None:
        if kind in KINDS_WITHOUT_SENTENCE or code == SERVER_ERROR:
            return []
        return [f"{place}: {code} has no sentence in {CATALOG_DIR}/{name}.json"]
    return [
        f"{place}: the sentence of {code} needs {{{value}}}, add .with(\"{value}\", ...)"
        for value in dict(PLACEHOLDER_RE.findall(sentence))
        if value not in values
    ]


def check_one_status(places: dict[str, dict[str, str]]) -> list[str]:
    return [
        f"{code} has more than one status: "
        + ", ".join(f"{kind} in {place}" for kind, place in sorted(kinds.items()))
        for code, kinds in sorted(places.items())
        if len(kinds) > 1
    ]


def check_catalogs(
    catalogs: dict[str, dict[str, str]], mentioned: dict[str, set[str]]
) -> list[str]:
    errors: list[str] = []
    homes: dict[str, list[str]] = defaultdict(list)
    everywhere = set().union(*mentioned.values())
    for name, catalog in catalogs.items():
        labels = catalogs[PLATFORM] | catalog
        used = everywhere if name == PLATFORM else mentioned[name]
        for key, sentence in catalog.items():
            homes[key].append(f"{name}.json")
            if "." not in key and key not in used:
                errors.append(f"{CATALOG_DIR}/{name}.json: no service raises {key}")
            for value, shape in PLACEHOLDER_RE.findall(sentence):
                if shape == "item" and f"item.{value}" not in labels:
                    errors.append(f"{CATALOG_DIR}/{name}.json: {key} needs item.{value}")
    errors.extend(
        f"{CATALOG_DIR}: {key} is written in {', '.join(files)}, keep one sentence"
        for key, files in homes.items()
        if len(files) > 1 and "." not in key
    )
    return errors


def check_workspace(root: pathlib.Path) -> list[str]:
    catalogs = {
        path.stem: json.loads(path.read_text(encoding="utf-8"))
        for path in sorted((root / CATALOG_DIR).glob("*.json"))
    }
    crates = {PLATFORM: "crates/*"} | {
        path.name.removesuffix("-service"): f"services/{path.name}"
        for path in sorted((root / "services").glob("*-service"))
    }
    shared: dict[str, str] = {}
    mentioned: dict[str, set[str]] = defaultdict(set)
    places: dict[str, dict[str, str]] = defaultdict(dict)
    errors: list[str] = []
    for name, crate in crates.items():
        sources = read_sources(root, crate)
        constants = shared | {k: v for s in sources.values() for k, v in CONST_RE.findall(s)}
        if name == PLATFORM:
            shared = constants
        catalog = catalogs[PLATFORM] | catalogs.get(name, {})
        for place, source in sources.items():
            mentioned[name].update(QUOTED_CODE_RE.findall(source))
            for raised in raised_in(place, source, constants):
                errors.extend(check_raised(raised, name, catalog))
                if raised.kind not in KINDS_WITHOUT_STATUS:
                    places[raised.code].setdefault(raised.kind, raised.place)
    return errors + check_one_status(places) + check_catalogs(catalogs, mentioned)


def main() -> int:
    errors = check_workspace(pathlib.Path(__file__).resolve().parent.parent)
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("error codes ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
