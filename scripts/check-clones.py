#!/usr/bin/env python3
import collections
import json
import os
import pathlib
import re
import sys

WINDOW = 8
MIN_SHARED_LINES = 12
MIN_SHARED_PART = 0.35
MAX_COPIES = 60
BASELINE = "scripts/clone-baseline.json"
SKIPPED_DIRS = {
    "node_modules",
    "dist",
    "dist-dev",
    "target",
    "generated",
    "contracts",
    "test",
    "tests",
}
SKIPPED_FILES = re.compile(r"\.spec\.|\.d\.ts$|(^|/)generated\.|-api/src/|/src/bin/")
IGNORED_LINES = ("import ", "use ", "} from", "//")
KINDS = {
    "web": (("apps", "packages"), (".ts", ".vue", ".css")),
    "rust": (("services", "crates"), (".rs",)),
}


def source_files(root, folders, extensions):
    for folder in folders:
        for current, dirs, names in os.walk(root / folder):
            dirs[:] = sorted(d for d in dirs if d not in SKIPPED_DIRS)
            for name in sorted(names):
                file = pathlib.Path(current, name).relative_to(root).as_posix()
                if name.endswith(extensions) and not SKIPPED_FILES.search(file):
                    yield file


def meaningful_lines(root, file):
    text = (root / file).read_text(encoding="utf-8")
    if file.endswith(".rs"):
        text = re.split(r"#\[cfg\(test\)\]\s*mod", text)[0]
    lines = (re.sub(r"\s+", " ", line).strip() for line in text.split("\n"))
    return [x for x in lines if len(x) > 3 and not x.startswith(IGNORED_LINES)]


def owner(file):
    return "/".join(file.split("/")[:2])


def shared_lines(lines, allowed):
    windows = collections.defaultdict(list)
    for file, content in lines.items():
        for start in range(len(content) - WINDOW + 1):
            windows[tuple(content[start : start + WINDOW])].append((file, start))
    pairs = collections.defaultdict(set)
    for places in windows.values():
        if len(places) < 2 or len(places) > MAX_COPIES:
            continue
        for left, start in places:
            for right, _ in places:
                if owner(left) < owner(right) and not allowed(left, right):
                    pairs[(left, right)].update(range(start, start + WINDOW))
    return pairs


def find_clusters(root, kind, allow):
    folders, extensions = KINDS[kind]
    groups = [set(entry["files"]) for entry in allow]
    lines = {
        file: meaningful_lines(root, file)
        for file in source_files(root, folders, extensions)
    }
    pairs = shared_lines(
        lines, lambda a, b: any(a in group and b in group for group in groups)
    )
    parent = {}

    def find(file):
        parent.setdefault(file, file)
        while parent[file] != file:
            file = parent[file]
        return file

    for (left, right), shared in pairs.items():
        shortest = min(len(lines[left]), len(lines[right]))
        if len(shared) >= max(MIN_SHARED_LINES, MIN_SHARED_PART * shortest):
            parent[find(left)] = find(right)

    members = collections.defaultdict(list)
    for file in list(parent):
        members[find(file)].append(file)
    clusters = []
    for files in members.values():
        sizes = [len(lines[file]) for file in files]
        clusters.append((sum(sizes) - max(sizes), sorted(files)))
    return sorted(clusters, reverse=True)


def allowance_errors(root, allow):
    for entry in allow:
        if not entry.get("reason", "").strip():
            yield f"allowance without a reason: {', '.join(entry['files'])}"
        for file in entry["files"]:
            if not (root / file).is_file():
                yield f"allowance names a missing file: {file}"


def main(args, root):
    path = root / BASELINE
    baseline = json.loads(path.read_text(encoding="utf-8"))
    allow = baseline["allow"]
    errors = list(allowance_errors(root, allow))
    for error in errors:
        print(error)
    clusters = {kind: find_clusters(root, kind, allow) for kind in KINDS}
    totals = {
        kind: sum(size for size, _ in found) for kind, found in clusters.items()
    }
    if "--update" in args:
        content = json.dumps({**totals, "allow": allow}, indent=2)
        path.write_text(content + "\n", encoding="utf-8")
        print(f"saved web {totals['web']}, rust {totals['rust']}")
        return 1 if errors else 0

    failed = bool(errors)
    for kind, total in totals.items():
        known = baseline[kind]
        print(f"{kind}: {total} copied lines, baseline {known}")
        if total < known:
            print(f"  fewer copies than before: run python3 scripts/check-clones.py --update")
        if total <= known:
            continue
        failed = True
        print("  share the new copy; every cluster, largest first:")
        for size, files in clusters[kind]:
            print(f"  [{size} lines] " + "\n      ".join(files))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:], pathlib.Path(__file__).resolve().parent.parent))
