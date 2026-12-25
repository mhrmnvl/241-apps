#!/usr/bin/env python3
import pathlib
import re
import sys

CLIENT_RE = re.compile(r"\bservice_clients::([a-z]+)\b")
URL_RE = re.compile(r"\b([A-Z]+)_SERVICE_URL\b")
KNOWN_EDGES = {("academic", "student"), ("student", "assessment")}
PAYROLL_PROVIDERS = {"academic", "presence"}


def read_edges(root: pathlib.Path) -> set[tuple[str, str]]:
    folders = sorted((root / "services").glob("*-service"))
    names = {folder.name.removesuffix("-service") for folder in folders}
    edges = {(name, "identity") for name in names - {"identity"}}
    for folder in folders:
        caller = folder.name.removesuffix("-service")
        for source in (folder / "src").rglob("*.rs"):
            text = source.read_text(encoding="utf-8")
            found = set(CLIENT_RE.findall(text))
            found |= {name.lower() for name in URL_RE.findall(text)}
            for provider in found & (names - {caller}):
                payroll = caller == "employee" and provider in PAYROLL_PROVIDERS
                edges.add(("payroll" if payroll else caller, provider))
    return edges


def find_cycle(edges: set[tuple[str, str]]) -> list[str]:
    calls: dict[str, list[str]] = {}
    for caller, provider in sorted(edges):
        calls.setdefault(caller, []).append(provider)
    done: set[str] = set()

    def walk(name: str, path: list[str]) -> list[str]:
        if name in path:
            return path[path.index(name) :] + [name]
        if name in done:
            return []
        for provider in calls.get(name, []):
            cycle = walk(provider, path + [name])
            if cycle:
                return cycle
        done.add(name)
        return []

    for name in sorted(calls):
        cycle = walk(name, [])
        if cycle:
            return cycle
    return []


def check(root: pathlib.Path) -> list[str]:
    edges = read_edges(root)
    errors = [
        f"identity may call no service, but it calls {provider}"
        for caller, provider in sorted(edges)
        if caller == "identity"
    ]
    errors += [
        f"{caller} -> {provider} is gone: remove it from KNOWN_EDGES"
        for caller, provider in sorted(KNOWN_EDGES - edges)
    ]
    if errors:
        return errors
    cycle = find_cycle(edges - KNOWN_EDGES)
    if cycle:
        errors.append(f"services call each other in a circle: {' -> '.join(cycle)}")
    return errors


def main() -> int:
    errors = check(pathlib.Path(__file__).resolve().parent.parent)
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("service graph ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
