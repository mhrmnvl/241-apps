#!/usr/bin/env python3
import json
import pathlib
import re
import sys

METHODS = ("get", "post", "put", "patch", "delete")
SEARCH_NAMES = {"keyword", "q", "query", "term"}
RANGE_NAMES = {"from", "to", "fromDate", "toDate", "startDate", "endDate"}
DATE_FORMATS = {"date", "date-time"}
DATE_NAME_RE = re.compile(r"^date$|Date$")
OWNER_RE = re.compile(r"/(?:user|classroom|active)/\{")
EXCEPTIONS = {
    "assessment DELETE /cocurricular-scores/activities/{id}: answers with a body": "the page shows the list that is left",
    "counseling CreateLetterInput.birthPlaceDate: a date without a format": "a line of the letter, place and date in words",
    "counseling LetterDetailDto.birthPlaceDate: a date without a format": "a line of the letter, place and date in words",
    "counseling UpdateLetterInput.birthPlaceDate: a date without a format": "a line of the letter, place and date in words",
    "exam DELETE /exam-packages/{id}/questions/{questionId}: answers with a body": "the page shows the package that is left",
    "employee BulkImportEmployeeRowDto.birthDate: a date without a format": "the cell of the file as typed, valid or not",
    "identity DELETE /profiles/me/photo: answers with a body": "the page shows the profile that is left",
    "portal GET /portal/public/search: search parameter q": "public address of the search page",
    "student BulkImportStudentRowDto.birthDate: a date without a format": "the cell of the file as typed, valid or not",
}


def resolve(document: dict, schema: dict) -> dict:
    while "$ref" in schema:
        schema = document["components"]["schemas"][schema["$ref"].split("/")[-1]]
    return schema


def properties(document: dict, schema: dict) -> dict:
    schema = resolve(document, schema)
    found: dict = {}
    for part in schema.get("allOf", []):
        found |= properties(document, part)
    return found | schema.get("properties", {})


def formats(document: dict, schema: dict) -> set[str]:
    schema = resolve(document, schema)
    found = {schema["format"]} if "format" in schema else set()
    for part in schema.get("oneOf", []) + schema.get("anyOf", []):
        found |= formats(document, part)
    return found


def is_text(schema: dict) -> bool:
    kind = schema.get("type", "string")
    return "string" in (kind if isinstance(kind, list) else [kind])


def operation_errors(document: dict, name: str, method: str, operation: dict) -> list[str]:
    errors = []
    for parameter in operation.get("parameters", []):
        if parameter["in"] != "query":
            continue
        if parameter["name"] in SEARCH_NAMES:
            errors.append(f"{name}: search parameter {parameter['name']}")
        if parameter["name"] in RANGE_NAMES:
            errors.append(f"{name}: date range parameter {parameter['name']}")
    for code, answer in operation.get("responses", {}).items():
        content = answer.get("content", {})
        if method == "delete" and code[0] == "2" and content:
            errors.append(f"{name}: answers with a body")
        if method != "get" and code == "200" and not content:
            errors.append(f"{name}: answers 200 without a body")
        body = content.get("application/json", {}).get("schema", {})
        meta = properties(document, body).get("meta", {})
        if "totalPages" in properties(document, meta):
            errors.append(f"{name}: meta has totalPages")
    return errors


def contract_errors(service: str, document: dict) -> list[str]:
    errors = []
    for path, operations in document["paths"].items():
        if OWNER_RE.search(path):
            errors.append(f"{service} {path}: name the owner as by-<owner>")
        for method in METHODS:
            if method in operations:
                name = f"{service} {method.upper()} {path}"
                errors += operation_errors(document, name, method, operations[method])
    for name, schema in document.get("components", {}).get("schemas", {}).items():
        for field, value in schema.get("properties", {}).items():
            if not DATE_NAME_RE.search(field) or not is_text(value):
                continue
            if not formats(document, value) & DATE_FORMATS:
                errors.append(f"{service} {name}.{field}: a date without a format")
    return errors


def check(root: pathlib.Path, exceptions: dict[str, str] | None = None) -> list[str]:
    allowed = EXCEPTIONS if exceptions is None else exceptions
    found = []
    for path in sorted((root / "contracts").glob("*/openapi.json")):
        document = json.loads(path.read_text(encoding="utf-8"))
        found += contract_errors(path.parent.name, document)
    errors = [error for error in found if error not in allowed]
    return errors + [f"{name}: remove the exception" for name in sorted(allowed.keys() - set(found))]


def main() -> int:
    errors = check(pathlib.Path(__file__).resolve().parent.parent)
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("api shape ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
