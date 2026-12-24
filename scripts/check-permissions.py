#!/usr/bin/env python3
import json
import pathlib
import re
import sys

CATALOG = "services/identity-service/catalog/permissions.json"
SIMPLE_LISTS = "services/academic-service/src/modules/reference_data/simple_lists/kind.rs"
RUST_RE = re.compile(r'"([a-z][a-z0-9-]*\.[a-z][a-z0-9-]*)"')
WEB_RE = re.compile(r"'([a-z][a-z0-9-]*\.[a-z][a-z0-9-]*)'")
GUARD_RE = re.compile(
    r"\b(?:can|canAny|canAll)\(([^()]*)\)"
    r"|\b(?:requiredPermissions?|anyPermissions?|permissions?):\s*(\[[^\]]*\]|'[^']*')"
)
LIST_RE = re.compile(r'^\s+\w+ => \("[a-z_]+", "([a-z-]+)"', re.MULTILINE)
LIST_ACTIONS = ("read", "create", "update", "delete")
DOTTED_RE = re.compile(r'"([A-Za-z_][\w-]*(?:\.[\w-]+)+)"')
ACTION_RE = re.compile(r"([a-z]+(?:-[a-z]+)*)\.(?![a-z]+ed\b)[a-z]+(?:-[a-z]+)*")
AUDIT_ONLY_RESOURCES = {
    "correspondence-signers",
    "correspondence-templates",
    "finance-cash-transfers",
    "finance-deposits",
    "finance-transfer-confirmations",
    "student-parents",
}


def read_catalog(root: pathlib.Path) -> set[str]:
    text = (root / CATALOG).read_text(encoding="utf-8")
    return {permission["code"] for permission in json.loads(text)}


def service_codes(root: pathlib.Path) -> set[str]:
    found: set[str] = set()
    for source in (root / "services").glob("*/src/**/*.rs"):
        found |= set(RUST_RE.findall(source.read_text(encoding="utf-8")))
    lists = LIST_RE.findall((root / SIMPLE_LISTS).read_text(encoding="utf-8"))
    return found | {f"{name}.{action}" for name in lists for action in LIST_ACTIONS}


def web_codes(root: pathlib.Path, modules: set[str]) -> dict[str, str]:
    found: dict[str, str] = {}
    for folder in ("apps", "packages"):
        for source in sorted((root / folder).glob("*/src/**/*")):
            if source.suffix not in (".ts", ".vue") or ".spec." in source.name:
                continue
            text = source.read_text(encoding="utf-8")
            guarded = " ".join(a or b for a, b in GUARD_RE.findall(text))
            codes = set(WEB_RE.findall(guarded))
            codes |= {code for code in WEB_RE.findall(text) if code.split(".")[0] in modules}
            for code in codes:
                found.setdefault(code, source.relative_to(root).as_posix())
    return found


def check_audit_actions(root: pathlib.Path, resources: set[str]) -> list[str]:
    errors = []
    for source in sorted((root / "services").glob("*/src/**/*.rs")):
        text = source.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        if "audit" not in text:
            continue
        for name in sorted(set(DOTTED_RE.findall(text))):
            match = ACTION_RE.fullmatch(name)
            if match is None or match.group(1) not in resources:
                path = source.relative_to(root).as_posix()
                errors.append(f"{path}: audit action '{name}' must be <permission resource>.<verb>")
    return errors


def check(root: pathlib.Path) -> list[str]:
    catalog = read_catalog(root)
    errors = [f"{code}: no service checks this permission" for code in sorted(catalog - service_codes(root))]
    modules = {code.split(".")[0] for code in catalog}
    web = web_codes(root, modules)
    errors += [
        f"{path}: '{code}' is not in the permission catalog"
        for code, path in sorted(web.items())
        if code not in catalog
    ]
    return errors + check_audit_actions(root, modules | AUDIT_ONLY_RESOURCES)


def main() -> int:
    errors = check(pathlib.Path(__file__).resolve().parent.parent)
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("permissions ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
