import os
import subprocess
import sys
from pathlib import Path

MOVE = Path(__file__).resolve().parents[1]
REPO = MOVE.parents[1]
OLD_REPO = Path(os.environ.get("OLD_REPO", str(Path.home() / "projects/241-apps")))
OLD_REF = "deploy-2026-12-16-5511faf"
CONTAINER = os.environ.get("MOVE_TEST_CONTAINER", "241-apps-postgres-1")
PREFIX = "movetest_"

sys.path.insert(0, str(MOVE))

import compare_schemas  # noqa: E402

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
    folder = REPO / "services" / (db + "-service") / "migrations"
    return [(path.name, path.read_text()) for path in sorted(folder.glob("*.sql"))]


def dump(db):
    done = subprocess.run(
        ["docker", "exec", CONTAINER, "pg_dump", "-U", compare_schemas.PG_USER, "-d", db],
        stdout=subprocess.PIPE, check=True)
    lines = done.stdout.decode().splitlines()
    return [line for line in lines if not line.startswith(("\\restrict", "\\unrestrict"))]
