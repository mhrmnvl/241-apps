import os
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlsplit

url = urlsplit(os.environ["DATABASE_URL"])
container, folder = sys.argv[1], Path(sys.argv[2])


def psql(sql):
    done = subprocess.run(
        ["docker", "exec", "-i", container, "psql", "-U", url.username, "-d", url.path[1:],
         "-X", "-q", "-A", "-t", "-v", "ON_ERROR_STOP=1"],
        input=sql.encode(), stdout=subprocess.PIPE)
    if done.returncode:
        sys.exit(1)
    return done.stdout.decode().strip()


if psql("SELECT to_regclass('public._sqlx_migrations') IS NULL") == "t":
    psql("CREATE TABLE _sqlx_migrations (version bigint PRIMARY KEY);" + "".join(
        "BEGIN;\n{}\n;COMMIT;\n".format(path.read_text()) for path in sorted(folder.glob("*.sql"))))
for path in sorted(folder.glob("sync/*.sql")):
    psql(path.read_text())
