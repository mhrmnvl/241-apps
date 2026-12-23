#!/usr/bin/env python3
import json
import pathlib
import re
import sys

MAX_PROD_LINES = 200
MAX_TEST_LINES = 400
TEST_SIZE_BASELINE_PATH = pathlib.Path(__file__).with_name("test-size-baseline.json")
SUPER_ADMIN_ALLOWED = pathlib.PurePosixPath(
    "crates/platform-core/src/access_control.rs"
)
ROLES_FIELD_ALLOWED = {
    SUPER_ADMIN_ALLOWED,
    pathlib.PurePosixPath("crates/platform-core/src/auth.rs"),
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
REFUSAL_RE = re.compile(
    r"(?:\b\w*Error::(?!internal\b)[a-z_]+\(\s*(?:\"[A-Z0-9_]+\"\s*,\s*)?"
    r"|,\s*(?=\"You )|errors\.push\(\s*|\bmessage:\s*|\berror:\s*Some\(\s*"
    r"|const [A-Z_]*(?:MSG|MESSAGE)[A-Z_]*: &str =\s*)"
    r"(?:format!\s*\(\s*)?\"((?:[^\"\\]|\\.)*)\"",
    re.S,
)
ENGLISH_RE = re.compile(
    r"\b(?:you|an|and|the|this|of|or|for|to|with|must|cannot|could|is|are|was|not|no(?!\.)|only"
    r"|already|invalid|requires|required|exceeds|exceeded|allowed|has|every|each|duplicate"
    r"|unsupported|please|failed|found|empty|maximum|between|expired|revoked|missing)\b",
    re.I,
)
STANDARD_LAYERS = ("envelope_rejection", "apply_standard_layers")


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


def find_english_refusals(source: str) -> list[tuple[int, str]]:
    production = source.split("#[cfg(test)]")[0]
    found = []
    for match in REFUSAL_RE.finditer(production):
        text = re.sub(r"\\\n\s*", "", match[1])
        if ENGLISH_RE.search(re.sub(r"\{[^}]*\}", "", text)):
            found.append((production.count("\n", 0, match.start(1)) + 1, text))
    return found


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
                errors.extend(
                    f"{rel}:{line}: refusal must be written in Indonesian: {text}"
                    for line, text in find_english_refusals(source)
                )
                if rel.match("services/*/src/app.rs") and not any(
                    name in source for name in STANDARD_LAYERS
                ):
                    errors.append(
                        f"{rel}: router needs envelope_rejection or apply_standard_layers"
                    )
                if rel != SUPER_ADMIN_ALLOWED:
                    match = ROLE_LITERAL_RE.search(source)
                    if match is not None:
                        errors.append(
                            f"{rel}: role-name literal {match.group(0)} forbidden outside {SUPER_ADMIN_ALLOWED}"
                        )
                if rel not in ROLES_FIELD_ALLOWED and ROLES_FIELD_RE.search(source):
                    errors.append(
                        f"{rel}: inspecting .roles field is forbidden outside platform-core auth/access_control"
                    )
    return errors


def main() -> int:
    root = (
        pathlib.Path(sys.argv[1]).resolve()
        if len(sys.argv) > 1
        else pathlib.Path(__file__).resolve().parent.parent
    )
    errors = check_workspace(root)
    if errors:
        for err in errors:
            print(err, file=sys.stderr)
        return 1
    print("guardrails ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
