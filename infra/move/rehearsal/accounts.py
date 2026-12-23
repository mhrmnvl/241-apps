import json
import os
import secrets
import sys
from collections import OrderedDict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from copy_db import Server, literal  # noqa: E402

ACTIVE = """SELECT u.id, r.code FROM users u JOIN user_roles x ON x.user_id = u.id JOIN roles r ON r.id = x.role_id
  JOIN profiles p ON p.user_id = u.id WHERE u.is_active AND u.deleted_at IS NULL ORDER BY u.last_login_at DESC NULLS LAST, u.id"""
HOMEROOM = """SELECT DISTINCT v.employee_id FROM classroom_supervisors v JOIN semesters s ON s.id = v.semester_id
  JOIN academic_years y ON y.id = s.academic_year_id
  WHERE y.is_active AND s.is_active AND v.deleted_at IS NULL AND s.deleted_at IS NULL"""
ENROLLED = """SELECT s.user_id FROM students s JOIN student_enrollments e ON e.student_id = s.id
  WHERE e.status = 'ACTIVE' AND e.deleted_at IS NULL AND s.deleted_at IS NULL"""


def main():
    server, target = Server(sys.argv[1]), Path(sys.argv[2])

    def column(db, sql):
        return [row[0] for row in server.read(db, sql)]

    held = OrderedDict()
    for user, code in server.read("identity", ACTIVE):
        held.setdefault(user, set()).add(code)
    employees = ", ".join(literal(e) for e in column("academic", HOMEROOM)) or "NULL"
    homeroom = set(column("hr", "SELECT user_id FROM employees WHERE deleted_at IS NULL AND id IN ({})".format(employees)))
    enrolled = set(column("student", ENROLLED))

    def matching(role):
        for user, codes in held.items():
            if role in ("TEACHER", "HOMEROOM_TEACHER"):
                fits = "TEACHER" in codes and not codes & {"SUPER_ADMIN", "OPERATOR"} \
                    and (user in homeroom) == (role == "HOMEROOM_TEACHER")
            elif role == "STUDENT":
                fits = role in codes and user in enrolled
            else:
                fits = role in codes and (role == "SUPER_ADMIN" or "SUPER_ADMIN" not in codes)
            if fits:
                yield user

    password = secrets.token_urlsafe(18)
    accounts = OrderedDict()
    for role in ("SUPER_ADMIN", "OPERATOR", "TEACHER", "HOMEROOM_TEACHER", "STUDENT"):
        user = next(matching(role), None)
        if not user:
            sys.exit("no active account for {}".format(role))
        login = column("identity", "SELECT identifier FROM users WHERE id = {}".format(literal(user)))[0]
        accounts[role] = {"login": login, "password": password, "userId": user}

    server.psql("postgres", "CREATE EXTENSION IF NOT EXISTS pgcrypto")
    known = column("postgres", "SELECT crypt({}, gen_salt('bf', 10))".format(literal(password)))[0]
    users = ", ".join(literal(account["userId"]) for account in accounts.values())
    for db in column("postgres", "SELECT datname FROM pg_database WHERE datname IN ('identity', 'identity_rust')"):
        server.psql(db, "UPDATE users SET password_hash = {} WHERE id IN ({})".format(literal(known), users))
    with os.fdopen(os.open(str(target), os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as handle:
        json.dump(accounts, handle, indent=1)
    print("\n".join(accounts))


if __name__ == "__main__":
    main()
