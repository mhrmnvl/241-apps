#!/usr/bin/env python3
import argparse
import json
import sys
from collections import OrderedDict
from pathlib import Path

from compare_answers import System
from copy_db import Server, literal

CARDS = "SELECT enrollment_id FROM report_cards WHERE is_published AND deleted_at IS NULL"
ENROLLMENTS = """SELECT id, classroom_id, semester_id FROM student_enrollments
  WHERE status = 'ACTIVE' AND deleted_at IS NULL AND id IN ({}) ORDER BY semester_id, classroom_id"""


def main():
    ap = argparse.ArgumentParser(description="Open every published rapor in the new system, one class and semester at a time")
    ap.add_argument("--new", required=True, metavar="URL", help="with {service} and {port}")
    ap.add_argument("--accounts", required=True, type=Path, help="JSON: role to login, password and userId; the first one asks")
    ap.add_argument("--pg", required=True, help="command before psql")
    args = ap.parse_args()

    server = Server(args.pg)
    cards = [row[0] for row in server.read("assessment", CARDS) if row]
    if not cards:
        sys.exit("no published rapor was found, nothing was opened")
    classes = OrderedDict()
    for card, classroom, semester in server.read("student", ENROLLMENTS.format(", ".join(map(literal, cards)))):
        classes.setdefault((classroom, semester), set()).add(card)
    wanted = sum(len(ids) for ids in classes.values())

    accounts = json.loads(args.accounts.read_text(), object_pairs_hook=OrderedDict)
    new, role = System(args.new, 1, accounts), next(iter(accounts))
    opened, refused = 0, 0
    for (classroom, semester), ids in classes.items():
        status, _, body, _ = new.get("assessment", "/report-card-formats/classrooms/{}/data?semesterId={}".format(
            classroom, semester), role)
        name = "class {}, semester {}: ".format(classroom, semester)
        if status != 200:
            refused += 1
            print(name + "status {}".format(status))
            continue
        students = json.loads(body.decode())["data"]["students"]
        left = ids - {student["enrollmentId"] for student in students if not student["isDraft"]}
        opened += len(ids) - len(left)
        if left:
            print(name + "{} published rapors are not in the answer".format(len(left)))
    print("{} of {} published rapors opened, {} classes asked, {} answers are not 200".format(
        opened, wanted, len(classes), refused))
    if len(cards) > wanted:
        print("{} published rapors have no active enrollment, the class print leaves them out".format(len(cards) - wanted))
    if opened < wanted or not wanted:
        sys.exit(1)


if __name__ == "__main__":
    main()
