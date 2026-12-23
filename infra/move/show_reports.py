#!/usr/bin/env python3
import json
import sys
from pathlib import Path

ROW = "{:<16}{:>8}{:>10}{:>13}{:>9}  {}"


def main():
    folder = Path(sys.argv[1])
    print(ROW.format("database", "tables", "rows", "differences", "seconds", "result"))
    for database in sys.argv[2:]:
        path = folder / (database + ".json")
        report = json.loads(path.read_text()) if path.exists() else None
        if not report:
            print(ROW.format(database, "-", "-", "-", "-", "not copied"))
            continue
        tables = report["tables"].values()
        print(ROW.format(database, len(tables), sum(t["before"] for t in tables),
                         sum(t["missing"] + t["extra"] for t in tables), report["seconds"],
                         "ok" if report["ok"] else "STOPPED"))
        for line in report.get("problem", "").splitlines():
            print("  stopped: " + line)
        for text in report["notes"]:
            print("  note: " + text)
        for name, left in sorted(report["skipped"].items()):
            if left["rows"]:
                print("  {} stays behind: {} rows, {}".format(name, left["rows"], left["reason"]))
        for table, rows in sorted(report["tables"].items()):
            if rows["added"]:
                print("  {}: {} rows added by the new system".format(table, rows["added"]))
        for table, rows in sorted(report["startRows"].items()):
            for what, text in (("putBack", "put back"), ("missing", "not in the old data")):
                if rows[what]:
                    more = ", and {} more in {}".format(len(rows[what]) - 12, path) if len(rows[what]) > 12 else ""
                    print("  {} {}: {}{}".format(table, text, ", ".join(rows[what][:12]), more))


if __name__ == "__main__":
    main()
