#!/usr/bin/env bash
set -euo pipefail

folder="${1:?usage: restore-test.sh <day-folder>}"
checks="${BACKUP_RESTORE_CHECKS:-$(dirname "${BASH_SOURCE[0]}")/restore-checks.txt}"
read -ra databases <<<"${BACKUP_DATABASES:-identity academic student employee presence inventory portal admission assessment exam finance correspondence counseling library}"
read -ra as_postgres <<<"${BACKUP_AS_POSTGRES:-}"

query() {
  "${as_postgres[@]}" psql -X -q -v ON_ERROR_STOP=1 -At -d "$1" -c "$2"
}

check() {
  local db="$1" scratch="$2" table ledger
  table=$(awk -v db="$db" '$1 == db { print $2; exit }' "$checks")
  [[ -n $table ]] || { echo "no restore check for $db" >&2; return 1; }
  "${as_postgres[@]}" pg_restore --exit-on-error --dbname="$scratch" <"$folder/$db.dump" &&
    ledger=$(query "$scratch" "SELECT CASE WHEN to_regclass('_sqlx_migrations') IS NULL THEN '_prisma_migrations' ELSE '_sqlx_migrations' END") &&
    query "$scratch" "SELECT count(*) FROM $ledger" >/dev/null &&
    query "$scratch" "SELECT count(*) FROM $table" >/dev/null
}

failed=0
for db in "${databases[@]}"; do
  scratch="restore_check_$db"
  if query postgres "DROP DATABASE IF EXISTS $scratch" &&
    query postgres "CREATE DATABASE $scratch" &&
    check "$db" "$scratch"; then
    echo "restored $db"
  else
    echo "FAILED restore of $db" >&2
    failed=1
  fi
  query postgres "DROP DATABASE IF EXISTS $scratch" || failed=1
done

exit "$failed"
