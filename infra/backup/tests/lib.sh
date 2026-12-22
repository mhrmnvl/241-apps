#!/usr/bin/env bash
set -euo pipefail

backup_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
tmp=$(mktemp -d)
db_a="backup_test_a_$$"
db_b="backup_test_b_$$"
export PG_CONTAINER="${PG_CONTAINER:-241-apps-postgres-1}"
export PG_CALLS="$tmp/pg-calls"

mkdir "$tmp/bin"
cat >"$tmp/bin/pg_dump" <<'SHIM'
#!/usr/bin/env bash
echo "$(basename "$0") $*" >>"$PG_CALLS"
exec docker exec -i -e PGUSER="${PGUSER:-mts241}" "$PG_CONTAINER" "$(basename "$0")" "$@"
SHIM
cp "$tmp/bin/pg_dump" "$tmp/bin/pg_restore"
cp "$tmp/bin/pg_dump" "$tmp/bin/psql"
chmod +x "$tmp/bin"/*
export PATH="$tmp/bin:$PATH"

sql() {
  psql -X -q -v ON_ERROR_STOP=1 -At -d "$1" -c "$2"
}

cleanup() {
  local db
  for db in "$db_a" "$db_b" "restore_check_$db_a" "restore_check_$db_b"; do
    sql postgres "DROP DATABASE IF EXISTS $db" 2>/dev/null || true
  done
  rm -rf "$tmp"
}
trap cleanup EXIT

for db in "$db_a" "$db_b"; do
  sql postgres "CREATE DATABASE $db"
  sql "$db" "CREATE TABLE _sqlx_migrations (version bigint); INSERT INTO _sqlx_migrations VALUES (1); CREATE TABLE users (id int); INSERT INTO users VALUES (1), (2);"
done

age-keygen -o "$tmp/key.txt" 2>/dev/null
export BACKUP_AGE_RECIPIENT
BACKUP_AGE_RECIPIENT=$(age-keygen -y "$tmp/key.txt")
export BACKUP_ROOT="$tmp/backups"
export BACKUP_DATABASES="$db_a $db_b"
export BACKUP_RCLONE_REMOTE=":local:$tmp/remote"

fail() {
  echo "FAIL: $1" >&2
  [[ -f $tmp/out ]] && cat "$tmp/out" >&2
  exit 1
}

backup() {
  bash "$backup_dir/backup.sh" >"$tmp/out" 2>&1
}
