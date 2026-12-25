import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

MOVE = Path(__file__).resolve().parents[1]
REPO = MOVE.parents[1]
OLD_REPO = Path(os.environ.get("OLD_REPO", str(Path.home() / "projects/241-apps")))
OLD_REF = "deploy-2026-12-16-5511faf"
CONTAINER = os.environ.get("MOVE_TEST_CONTAINER", "241-apps-postgres-1")
PREFIX = "movetest_"

sys.path.insert(0, str(MOVE))

import compare_schemas

PG = compare_schemas.Postgres(CONTAINER)


def name(label):
    return "{}{}_{}".format(PREFIX, os.getpid(), label)


def psql(db, sql):
    return PG.psql(db, sql)


def drop(*names):
    PG.drop(names)


def old_migrations(db):
    return compare_schemas.migrations(
        OLD_REPO, OLD_REF, "services/{}-service/prisma/migrations".format(db), r"/migration\.sql$")


def new_migrations(db):
    folder = REPO / "services" / ({"hr": "employee"}.get(db, db) + "-service") / "migrations"
    return [(path.name, path.read_text()) for path in sorted(folder.glob("*.sql"))]


def dump(db):
    done = subprocess.run(
        ["docker", "exec", CONTAINER, "pg_dump", "-U", compare_schemas.PG_USER, "-d", db],
        stdout=subprocess.PIPE, check=True)
    lines = done.stdout.decode().splitlines()
    return [line for line in lines if not line.startswith(("\\restrict", "\\unrestrict"))]


def address():
    port = subprocess.check_output(["docker", "port", CONTAINER, "5432"]).decode().splitlines()[0].rsplit(":", 1)[1]
    password = subprocess.check_output(["docker", "exec", CONTAINER, "printenv", "POSTGRES_PASSWORD"]).decode().strip()
    return "postgres://{}:{}@127.0.0.1:{}/other".format(compare_schemas.PG_USER, password, port)


def copy(database, source, target, files, migrate, *more, zone="Asia/Jakarta",
         url="postgres://mts241:move-secret@127.0.0.1:5432/other?sslmode=disable"):
    with tempfile.TemporaryDirectory() as folder:
        report = Path(folder) / "report.json"
        done = subprocess.run(
            [sys.executable, str(MOVE / "copy_db.py"), "--database", database, "--source", source,
             "--target", target, "--files", str(files), "--report", str(report), "--migrate", migrate,
             "--pg", "docker exec -i -e PGUSER={} -e PGTZ={} {}".format(compare_schemas.PG_USER, zone, CONTAINER),
             *more],
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            env=dict(os.environ, MIGRATE_URL=url))
        text = report.read_text() if report.exists() else "{}"
    return done.returncode, done.stdout.decode(), json.loads(text)


def move_files(case, db, queries=True):
    folder = tempfile.TemporaryDirectory()
    case.addCleanup(folder.cleanup)
    files = Path(folder.name) / "move"
    files.mkdir()
    for part in ("queries", "after", "totals"):
        shutil.copytree(str(MOVE / part), str(files / part))
    if not queries:
        (files / "queries" / (db + ".sql")).write_text("SELECT 1 WHERE false;")
    shutil.copy(str(MOVE / "rules.json"), str(files))
    (files / "new").mkdir()
    for name, sql in new_migrations(db):
        (files / "new" / name).write_text(sql)
    return files


def fake_migrate(folder):
    return "{} {} {} {}".format(sys.executable, MOVE / "tests/fake_migrate.py", CONTAINER, folder)


def exists(db):
    return psql("postgres", "SELECT count(*) FROM pg_database WHERE datname = '{}'".format(db)).strip() == "1"
