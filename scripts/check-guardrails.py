#!/usr/bin/env python3
import json
import pathlib
import re
import sys

MAX_PROD_LINES = 200
MAX_TEST_LINES = 400
TEST_SIZE_BASELINE_PATH = pathlib.Path(__file__).with_name("test-size-baseline.json")
TABLE_WRITERS_PATH = pathlib.Path(__file__).with_name("table-writers.json")
REQUEST_NAMES_PATH = pathlib.Path(__file__).with_name("request-names.json")
TABLE_WRITE_RE = re.compile(
    r"(?<!FOR )(?<!KEY )(?<!DO )\b(?:INSERT\s+INTO|UPDATE)[\s\\]+(?!OF\b|SET\b|SKIP\b|NOWAIT\b)([a-z_]+)"
)
SUPER_ADMIN_ALLOWED = pathlib.PurePosixPath(
    "crates/service-kit/src/access_control.rs"
)
ROLES_FIELD_ALLOWED = {
    SUPER_ADMIN_ALLOWED,
    pathlib.PurePosixPath("crates/service-kit/src/auth.rs"),
}
FORBIDDEN_ROLE_LITERALS = (
    "SUPER_ADMIN",
    "LIBRARIAN",
    "PRINCIPAL",
    "TEACHER",
    "ADMIN",
    "ACADEMIC_ADMIN",
    "FINANCE_STAFF",
    "TREASURER",
    "COUNSELOR",
    "STUDENT_AFFAIRS_STAFF",
    "VICE_PRINCIPAL_STUDENT_AFFAIRS",
    "OPERATOR",
)
ROLE_LITERAL_RE = re.compile(
    r'"(' + "|".join(FORBIDDEN_ROLE_LITERALS) + r')"'
)
ROLES_FIELD_RE = re.compile(r"\.roles\b")
HANDLER_RE = re.compile(
    r"#\[utoipa::path\(.*?\)\]\s*(?:#\[[^\]]*\]\s*)*pub(?:\([^)]*\))? (?:async )?fn (\w+)",
    re.DOTALL,
)
STANDARD_LAYERS = ("with_request_log", "apply_standard_layers")
SERVICE_CALL_RE = re.compile(
    r"\.(get_data|get_optional|get_page|get_all|post_data|request|request_as)\("
)
PERSONAL_FIELDS = {"nik", "birthPlace", "birthDate", "email", "phone", "kkNumber", "npwp"}
APPLICANT_FIELDS = {"nik", "birthPlace", "birthDate", "email", "phone"}
PERSONAL_LIST_EXCEPTIONS = {
    ("admission", "/admissions/applications"): APPLICANT_FIELDS,
    ("correspondence", "/correspondence/lookups/students"): {"birthPlace", "birthDate"},
}


FILTER_NAMES = {
    "q": "search",
    "keyword": "search",
    "from": "fromDate",
    "to": "toDate",
    "dateFrom": "fromDate",
    "dateTo": "toDate",
    "startDate": "fromDate",
    "endDate": "toDate",
    "includeInactive": "isActive",
    "active": "isActive",
    "state": "status",
}
OAUTH_PATHS = ("/auth/", "/sso/")


def find_comment_line(source: str) -> int | None:
    i = 0
    n = len(source)
    line = 1
    while i < n:
        ch = source[i]
        if ch == "\n":
            line += 1
            i += 1
            continue
        if ch == "r" and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")):
            j = i + 1
            if j < n and source[j] == "b":
                j += 1
            hashes = 0
            while j < n and source[j] == "#":
                hashes += 1
                j += 1
            if j < n and source[j] == '"':
                end_seq = '"' + "#" * hashes
                close = source.find(end_seq, j + 1)
                if close == -1:
                    return None
                line += source[i : close + len(end_seq)].count("\n")
                i = close + len(end_seq)
                continue
        if ch == "b" and i + 1 < n and source[i + 1] == "r":
            j = i + 2
            hashes = 0
            while j < n and source[j] == "#":
                hashes += 1
                j += 1
            if j < n and source[j] == '"':
                end_seq = '"' + "#" * hashes
                close = source.find(end_seq, j + 1)
                if close == -1:
                    return None
                line += source[i : close + len(end_seq)].count("\n")
                i = close + len(end_seq)
                continue
        if ch == '"':
            i += 1
            while i < n:
                if source[i] == "\\":
                    i += 2
                    continue
                if source[i] == "\n":
                    line += 1
                if source[i] == '"':
                    i += 1
                    break
                i += 1
            continue
        if ch == "'":
            if i + 2 < n and source[i + 1] == "\\":
                end = source.find("'", i + 2)
                if end != -1 and end - i <= 8:
                    i = end + 1
                    continue
            elif i + 2 < n and source[i + 2] == "'":
                i += 3
                continue
            i += 1
            continue
        if ch == "/" and i + 1 < n and source[i + 1] in ("/", "*"):
            return line
        i += 1
    return None


def count_prod_lines(source: str) -> int:
    lines = source.splitlines()
    count = 0
    skip_cfg_test = False
    brace_depth = 0
    seen_open = False
    for raw in lines:
        stripped = raw.strip()
        if not skip_cfg_test and stripped == "#[cfg(test)]":
            skip_cfg_test = True
            brace_depth = 0
            seen_open = False
            continue
        if skip_cfg_test:
            opens = raw.count("{")
            closes = raw.count("}")
            if opens > 0:
                seen_open = True
            brace_depth += opens - closes
            if seen_open and brace_depth <= 0:
                skip_cfg_test = False
            continue
        if stripped:
            count += 1
    return count


def count_nonempty_lines(source: str) -> int:
    return sum(1 for line in source.splitlines() if line.strip())


def load_test_size_baseline() -> dict[str, int]:
    if not TEST_SIZE_BASELINE_PATH.exists():
        return {}
    raw = json.loads(TEST_SIZE_BASELINE_PATH.read_text(encoding="utf-8"))
    return {str(key): int(value) for key, value in raw.items()}


def check_test_file_size(
    rel: pathlib.PurePosixPath, source: str, baseline: dict[str, int]
) -> str | None:
    lines = count_nonempty_lines(source)
    frozen = baseline.get(str(rel))
    if frozen is None:
        if lines > MAX_TEST_LINES:
            return f"{rel}: {lines} non-empty test lines exceeds limit {MAX_TEST_LINES}"
        return None
    if lines > frozen:
        return (
            f"{rel}: {lines} non-empty test lines exceeds frozen baseline {frozen}; "
            f"split the file instead of growing it"
        )
    return None


def personal_fields(schema: dict, schemas: dict, seen: frozenset = frozenset()) -> set[str]:
    if "$ref" in schema:
        name = schema["$ref"].rsplit("/", 1)[-1]
        if name in seen or name not in schemas:
            return set()
        return personal_fields(schemas[name], schemas, seen | {name})
    found: set[str] = set()
    for part in ("allOf", "oneOf", "anyOf"):
        for option in schema.get(part, []):
            found |= personal_fields(option, schemas, seen)
    if isinstance(schema.get("items"), dict):
        found |= personal_fields(schema["items"], schemas, seen)
    for name, child in schema.get("properties", {}).items():
        if name in PERSONAL_FIELDS:
            found.add(name)
        elif name not in ("personal", "letterheadSnapshot"):
            found |= personal_fields(child, schemas, seen)
    return found


def check_personal_lists(
    root: pathlib.Path, exceptions: dict[tuple[str, str], set[str]] | None = None
) -> list[str]:
    allowed = PERSONAL_LIST_EXCEPTIONS if exceptions is None else exceptions
    errors: list[str] = []
    returned: dict[tuple[str, str], set[str]] = {}
    for contract in sorted((root / "contracts").glob("*/openapi.json")):
        document = json.loads(contract.read_text(encoding="utf-8"))
        schemas = document.get("components", {}).get("schemas", {})
        service = contract.parent.name
        for path, operations in document["paths"].items():
            answer = operations.get("get", {}).get("responses", {}).get("200", {})
            schema = answer.get("content", {}).get("application/json", {}).get("schema", {})
            schema = schemas.get(schema.get("$ref", "").rsplit("/", 1)[-1], schema)
            fields = schema.get("properties", {})
            if "meta" not in fields or fields.get("data", {}).get("type") != "array":
                continue
            found = personal_fields(fields["data"], schemas)
            returned[(service, path)] = found
            extra = sorted(found - allowed.get((service, path), set()))
            if extra:
                errors.append(
                    f"{service} GET {path}: a list must not return {', '.join(extra)} outside personal"
                )
    for (service, path), fields in sorted(allowed.items()):
        gone = sorted(fields - returned.get((service, path), set()))
        if gone and (root / "contracts" / service).exists():
            errors.append(
                f"{service} {path} no longer returns {', '.join(gone)}: remove the exception"
            )
    return errors


def find_table_writers(root: pathlib.Path) -> dict[str, set[str]]:
    writers: dict[str, set[str]] = {}
    for path in sorted(root.glob("services/*/src/**/*.rs")):
        service, _, *inside = path.relative_to(root / "services").parts
        if inside[0] == "seeds":
            continue
        module = inside[1] if inside[0] == "modules" else inside[0]
        source = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        for table in TABLE_WRITE_RE.findall(source):
            writers.setdefault(f"{service}/{table}", set()).add(module.removesuffix(".rs"))
    return writers


def check_table_writers(root: pathlib.Path, listed: dict | None = None) -> list[str]:
    if listed is None:
        listed = json.loads(TABLE_WRITERS_PATH.read_text(encoding="utf-8"))
    errors = []
    found = find_table_writers(root)
    for table, modules in sorted(found.items()):
        if table not in listed:
            if len(modules) > 1:
                names = ", ".join(sorted(modules))
                errors.append(f"{table} is written by {names}: use one module")
            continue
        owner, also = listed[table]["owner"], listed[table]["also"]
        for module in sorted(modules - {owner} - also.keys()):
            errors.append(f"{table} belongs to {owner}: {module} must not write it")
    for table, entry in sorted(listed.items()):
        for module, reason in sorted(entry["also"].items()):
            if module not in found.get(table, set()):
                errors.append(f"{table}: {module} no longer writes it")
            elif not reason:
                errors.append(f"{table}: {module} needs a reason")
    return errors


def check_file_name(rel: pathlib.PurePosixPath) -> str | None:
    if rel.match("services/*/tests/*.rs") and not rel.stem.endswith("_tests"):
        return f"{rel}: name an integration test file <subject>_tests.rs"
    if "dtos" in rel.parts or re.search(r"(^|_)dtos$", rel.stem):
        return f"{rel}: call the file or folder dto"
    if rel.stem.endswith("_uc"):
        return f"{rel}: name a use case after its action, without _uc"
    if rel.parts[0] == "services" and rel.parts[2:4] == ("src", "platform"):
        return f"{rel}: clients of other services live in src/clients"
    return None


def check_request_names(root: pathlib.Path, known: dict | None = None) -> list[str]:
    if known is None:
        known = json.loads(REQUEST_NAMES_PATH.read_text(encoding="utf-8"))
    errors: list[str] = []
    for path in sorted((root / "contracts").glob("*/openapi.json")):
        service = path.parent.name
        found = set()
        for methods in json.loads(path.read_text(encoding="utf-8"))["paths"].values():
            for operation in methods.values():
                content = operation.get("requestBody", {}).get("content", {})
                if "$ref" in (schema := content.get("application/json", {}).get("schema", {})):
                    found.add(schema["$ref"].rsplit("/", 1)[1])
        old = {name for name in found if not name.endswith("Request")}
        frozen = set(known.get(service, []))
        errors += [f"{service}: name the request body {n} <Action><Resource>Request" for n in sorted(old - frozen)]
        errors += [f"{service}: {n} is gone, take it out of request-names.json" for n in sorted(frozen - old)]
    return errors


LAYER_LIMITS = {
    "domain": (("axum::", "sqlx::", "reqwest::"), ("repo", "use_cases", "http")),
    "repo": (("axum::", "reqwest::"), ("use_cases", "http")),
    "use_cases": (("axum::", "sqlx::query"), ("http",)),
    "http": (("sqlx::query",), ()),
}


def find_layer(rel: pathlib.PurePosixPath) -> str | None:
    for part in rel.parts[4:]:
        name = part.removesuffix(".rs")
        if name.endswith("_domain"):
            return "domain"
        if name in LAYER_LIMITS or name == "dto":
            return name
    return None


def check_layers(root: pathlib.Path) -> list[str]:
    errors = []
    for path in sorted(root.glob("services/*/src/modules/**/*.rs")):
        rel = pathlib.PurePosixPath(path.relative_to(root).as_posix())
        layer = find_layer(rel)
        if layer not in LAYER_LIMITS or path.stem.endswith("tests"):
            continue
        source = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        packages, layers = LAYER_LIMITS[layer]
        used = [name.removesuffix("::") for name in packages if name in source]
        used += [
            name
            for name in layers
            if re.search(rf"\b(?:crate|super|self)::(?:\w+::)*{name}\b", source)
        ]
        errors += [f"{rel}: {layer} must not use {name}" for name in used]
    return errors


def check_duration_names(root: pathlib.Path) -> list[str]:
    return [
        f"{path.relative_to(root)}: {name} has the unit in its name, write it in the value (60s, 15m)"
        for path in sorted((root / "services").glob("*/.env.example"))
        for name in re.findall(r"(?m)^#? ?([A-Z0-9_]+_(?:MS|SECS|SECONDS|MINUTES|HOURS|DAYS))=", path.read_text(encoding="utf-8"))
    ]


def check_filter_names(root: pathlib.Path) -> list[str]:
    errors = []
    for contract in sorted(root.glob("contracts/*/openapi.json")):
        for path, operations in json.loads(contract.read_text())["paths"].items():
            for operation in operations.values():
                parameters = operation.get("parameters", []) if isinstance(operation, dict) else []
                for name in (p["name"] for p in parameters if p["in"] == "query"):
                    if name in FILTER_NAMES and not path.startswith(OAUTH_PATHS):
                        errors.append(f"{contract.parent.name} {path}: filter {name} must be {FILTER_NAMES[name]}")
    return errors


ENDPOINT_RE = re.compile(r"(.*?)\n\)\].*?\bfn (\w+)(.*?)\n?\)\s*->", re.S)
CALLERS = {
    "AuthenticatedUser": None,
    "ProvisioningToken": 'security(("provisioningToken" = []))',
    ": Caller": 'security(("bearerAuth" = []), ("provisioningToken" = []))',
    "AuthenticatedDevice": 'security(("deviceToken" = []))',
}


def check_endpoint_callers(root: pathlib.Path) -> list[str]:
    errors = []
    for path in sorted((root / "services").glob("*/src/**/*.rs")):
        for part in path.read_text(encoding="utf-8").split("#[utoipa::path(")[1:]:
            described, name, arguments = ENDPOINT_RE.match(part).groups()
            caller = next((c for c in CALLERS if c in arguments), None)
            wanted = CALLERS[caller] if caller else "security(())"
            shared = ["401", "403"] if caller else []
            shared += ["400"] if re.search(r"\bparams\(|\brequest_body\b", described) else []
            shared += ["413", "422"] if "request_body" in described else []
            written = [status for status in shared if f"status = {status}" in described]
            if written or "ErrorEnvelope" in described:
                where = path.relative_to(root).as_posix()
                what = ", ".join(written) or "error bodies"
                errors.append(f"{where}: {name} gets its {what} from service_kit::openapi::document")
            if wanted is None and "security(" not in described:
                continue
            if wanted is None or wanted not in " ".join(described.split()):
                where = path.relative_to(root).as_posix()
                errors.append(f"{where}: {name} must say {wanted or 'no security, a signed-in person is the default'}")
    return errors


def check_workspace(
    root: pathlib.Path, test_size_baseline: dict[str, int] | None = None
) -> list[str]:
    baseline = (
        load_test_size_baseline() if test_size_baseline is None else test_size_baseline
    )
    errors: list[str] = []
    for base in ("crates", "services"):
        base_dir = root / base
        if not base_dir.exists():
            continue
        for rs_file in sorted(base_dir.rglob("*.rs")):
            rel = pathlib.PurePosixPath(rs_file.relative_to(root).as_posix())
            if "target" in rel.parts:
                continue
            name_error = check_file_name(rel)
            if name_error is not None:
                errors.append(name_error)
            source = rs_file.read_text(encoding="utf-8")
            comment_line = find_comment_line(source)
            if comment_line is not None:
                errors.append(
                    f"{rel}:{comment_line}: comment forbidden by zero-comment guardrail"
                )
            if "tests" in rel.parts:
                size_error = check_test_file_size(rel, source, baseline)
                if size_error is not None:
                    errors.append(size_error)
            is_prod = "src" in rel.parts and "tests" not in rel.parts
            if is_prod:
                prod_lines = count_prod_lines(source)
                if prod_lines > MAX_PROD_LINES:
                    errors.append(
                        f"{rel}: {prod_lines} non-empty production lines exceeds limit {MAX_PROD_LINES}"
                    )
                if rel.match("services/*/src/app.rs") and not any(
                    name in source for name in STANDARD_LAYERS
                ):
                    errors.append(
                        f"{rel}: router needs with_request_log or apply_standard_layers"
                    )
                if (
                    rel.parts[0] == "services"
                    and "ServiceClient" in source
                    and SERVICE_CALL_RE.search(source)
                ):
                    errors.append(
                        f"{rel}: call other services through crates/service-clients"
                    )
                for handler in HANDLER_RE.findall(source):
                    if not handler.startswith("handle_"):
                        errors.append(f"{rel}: handler {handler} must start with handle_")
                if rel != SUPER_ADMIN_ALLOWED:
                    match = ROLE_LITERAL_RE.search(source)
                    if match is not None:
                        errors.append(
                            f"{rel}: role-name literal {match.group(0)} forbidden outside {SUPER_ADMIN_ALLOWED}"
                        )
                if rel not in ROLES_FIELD_ALLOWED and ROLES_FIELD_RE.search(source):
                    errors.append(
                        f"{rel}: inspecting .roles field is forbidden outside service-kit auth/access_control"
                    )
    return errors


def main() -> int:
    root = (
        pathlib.Path(sys.argv[1]).resolve()
        if len(sys.argv) > 1
        else pathlib.Path(__file__).resolve().parent.parent
    )
    errors = (
        check_workspace(root)
        + check_filter_names(root)
        + check_personal_lists(root)
        + check_table_writers(root)
        + check_request_names(root)
        + check_duration_names(root)
        + check_layers(root)
        + check_endpoint_callers(root)
    )
    if errors:
        for err in errors:
            print(err, file=sys.stderr)
        return 1
    print("guardrails ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
