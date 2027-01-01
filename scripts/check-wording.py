#!/usr/bin/env python3
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOLDERS = ("apps", "packages", "services", "crates")
SKIPPED = re.compile(
    r"/migrations/|/data/|/tests/|\.spec\.ts$|^packages/[a-z]+-api/|CHANGELOG"
)
TEXT = re.compile(r"\.(vue|ts|html|json|rs)$")
WORDS = (
    (re.compile(r"\bsantri(wati)?\b", re.IGNORECASE), "siswa"),
    (re.compile(r"\bPSB\b(?!-)"), "PPDB"),
)
OPTIONAL_MARKER = re.compile(
    r"\(\s*(?:opsional|boleh kosong|tidak wajib|jika ada|bila ada|optional)\s*\)",
    re.IGNORECASE,
)
ACTION_WORDS = (
    (re.compile(r"\b(di|meng)?-?edit\b", re.IGNORECASE), "ubah"),
    (re.compile(r"\b(di|meng)?-?import\b", re.IGNORECASE), "impor"),
    (re.compile(r"\b(di|meng)?-?export\b", re.IGNORECASE), "ekspor"),
    (re.compile(r"\b(di|me)?-?reset\b", re.IGNORECASE), "atur ulang"),
    (re.compile(r"\bpassword\b", re.IGNORECASE), "kata sandi"),
    (re.compile(r"\blogout\b", re.IGNORECASE), "keluar"),
)
WEB_TEXT = re.compile(r"^(apps|packages)/(?!.*routeAccess).*\.(vue|ts|json)$")
SHOWN = re.compile(
    r"""'(?P<single>[^'\n]*)'|"(?P<double>[^"\n]*)"|`(?P<back>[^`\n]*)`"""
    r"""|>(?P<tag>[^<>{}\n]+)<|^\s*(?P<line>[A-Z][^<>{}=;:'"`()]*)$""",
)
SENTENCE = re.compile(r"^[A-Z]|[A-Za-z] [A-Za-z]")
CODE_VALUE = re.compile(r"[=;(){}]|=>|\?\.|^[A-Z_]+$|^\S*[/@]\S*$")
ALLOWED_PHRASES = re.compile(r"daurah santri", re.IGNORECASE)
ALLOWED_FILES = {"services/assessment-service/src/modules/persis_report/roster.rs"}


def problems_in(text: str) -> list[tuple[int, str, str]]:
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        rest = ALLOWED_PHRASES.sub("", line)
        for pattern, wanted in WORDS:
            for match in pattern.finditer(rest):
                found.append((number, match.group(0), wanted))
    return found


def web_problems_in(text: str) -> list[tuple[int, str, str]]:
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        if re.match(r"\s*(import|export)\b", line):
            continue
        for shown in SHOWN.finditer(line):
            words = next(group for group in shown.groups() if group is not None).strip()
            if not SENTENCE.search(words):
                continue
            for match in OPTIONAL_MARKER.finditer(words):
                found.append((number, match.group(0), "remove optional marker"))
            if CODE_VALUE.search(words):
                continue
            for pattern, wanted in ACTION_WORDS:
                for match in pattern.finditer(words):
                    found.append((number, match.group(0), wanted))
    return found


def source_files(root: Path) -> list[str]:
    listed = subprocess.check_output(["git", "ls-files", *FOLDERS], cwd=root, text=True)
    return [
        name
        for name in listed.splitlines()
        if TEXT.search(name)
        and not SKIPPED.search(name)
        and name not in ALLOWED_FILES
        and (root / name).is_file()
    ]


def main() -> int:
    failed = False
    for name in source_files(ROOT):
        text = (ROOT / name).read_text(encoding="utf-8")
        problems = problems_in(text) + (
            web_problems_in(text) if WEB_TEXT.search(name) else []
        )
        for number, word, wanted in problems:
            failed = True
            print(f'{name}:{number}: write "{wanted}" instead of "{word}"')
    print("wording has problems" if failed else "wording OK")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
