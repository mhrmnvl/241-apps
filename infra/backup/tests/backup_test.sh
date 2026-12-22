#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

mkdir -p "$BACKUP_ROOT/2026-12-07" "$BACKUP_ROOT/2026-12-08" "$BACKUP_ROOT/2026-12-20" "$BACKUP_ROOT/manual"
echo old >"$BACKUP_ROOT/2026-12-20/marker"
export BACKUP_DATE=2026-12-21

backup || fail "good run exits non-zero"
day="$BACKUP_ROOT/$BACKUP_DATE"
for db in "$db_a" "$db_b"; do
  age -d -i "$tmp/key.txt" "$day/$db.dump.age" | pg_restore --list | grep -q users || fail "$db does not decrypt and list"
  [[ ! -e $day/$db.dump ]] || fail "plain dump of $db left behind"
done
(cd "$day" && sha256sum --quiet -c SHA256SUMS) || fail "checksums"
[[ $(stat -c %a "$day") == 700 ]] || fail "folder mode"
[[ $(stat -c %a "$day/$db_a.dump.age") == 600 ]] || fail "file mode"
[[ ! -e $BACKUP_ROOT/2026-12-07 ]] || fail "day older than 14 days kept"
[[ -d $BACKUP_ROOT/2026-12-08 && -d $BACKUP_ROOT/manual ]] || fail "kept folder removed"

mkdir -p "$BACKUP_ROOT/2026-12-01"
good=$(sha256sum "$day/$db_a.dump.age")
export BACKUP_DATABASES="$db_a missing_$$"
if backup; then fail "missing database exits zero"; fi
[[ -s $day/$db_b.dump.age ]] || fail "earlier good dump removed"
[[ ! -e $day/missing_$$.dump.age && ! -e $day/missing_$$.dump && ! -e $day/missing_$$.dump.partial ]] || fail "failed dump left files"
[[ $(sha256sum "$day/$db_a.dump.age") != "$good" ]] || fail "other database not dumped"
[[ $(cat "$BACKUP_ROOT/2026-12-20/marker") == old ]] || fail "yesterday changed"
[[ -d $BACKUP_ROOT/2026-12-01 ]] || fail "pruned after a failed run"

for recipient in "" "not-a-key"; do
  : >"$PG_CALLS"
  if BACKUP_AGE_RECIPIENT="$recipient" backup; then fail "recipient '$recipient' accepted"; fi
  [[ ! -s $PG_CALLS ]] || fail "pg_dump ran with recipient '$recipient'"
done

echo PASS
