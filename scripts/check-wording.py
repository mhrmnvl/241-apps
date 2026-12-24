#!/usr/bin/env python3
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOLDERS = ("apps", "packages", "services", "crates")
SKIPPED = re.compile(r"/migrations/|/data/|/tests/|\.spec\.ts$|^packages/[a-z]+-api/|CHANGELOG")
TEXT = re.compile(r"\.(vue|ts|html|json|rs)$")
WORDS = ((re.compile(r"\bsantri(wati)?\b", re.IGNORECASE), "siswa"),)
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
        for number, word, wanted in problems_in(text):
            failed = True
            print(f'{name}:{number}: write "{wanted}" instead of "{word}"')
    print("wording has problems" if failed else "wording OK")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
