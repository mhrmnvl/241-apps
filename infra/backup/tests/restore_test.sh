#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

export SINK="$tmp/sink"
cat >"$tmp/bin/curl" <<'SHIM'
#!/usr/bin/env bash
cat >>"$SINK"
printf '%s\n' "$*" >>"$SINK"
SHIM
chmod +x "$tmp/bin/curl"
export TELEGRAM_BOT_TOKEN=test-token TELEGRAM_CHAT_ID=42 TELEGRAM_API_URL=https://sink.invalid
printf '%s users\n' "$db_a" "$db_b" >"$tmp/checks.txt"
export BACKUP_RESTORE_CHECKS="$tmp/checks.txt"

scratch() {
  sql postgres "SELECT count(*) FROM pg_database WHERE datname LIKE 'restore_check_backup_test_%_$$'"
}

restore() {
  bash "$backup_dir/restore-test.sh" "$1" >"$tmp/out" 2>&1
}

export BACKUP_DATE=2026-12-20
backup || fail "good Sunday run exits non-zero"
[[ $(grep -c '^restored ' "$tmp/out") == 2 ]] || fail "restore test did not run on Sunday"
[[ -z $(compgen -G "$BACKUP_ROOT/$BACKUP_DATE/*.dump") ]] || fail "plain dumps left after success"
[[ $(scratch) == 0 ]] || fail "scratch databases left"
[[ ! -e $SINK ]] || fail "success sent a message"

export BACKUP_DATE=2026-12-21
backup || fail "good Monday run exits non-zero"
if grep -q '^restored ' "$tmp/out"; then fail "restore test ran on Monday"; fi

[[ ! -e $SINK ]] || fail "a small bucket sent a message"

BACKUP_WARN_GB=0 backup || fail "a full bucket fails the backup"
grep -q "241-apps backup uses 0.0 GB offsite" "$SINK" || fail "no alert for a full bucket"

mkdir "$tmp/broken"
for db in "$db_a" "$db_b"; do
  pg_dump --format=custom --dbname="$db" >"$tmp/broken/$db.dump"
done
truncate -s "$(($(stat -c %s "$tmp/broken/$db_a.dump") * 6 / 10))" "$tmp/broken/$db_a.dump"
if restore "$tmp/broken"; then fail "truncated dump passes"; fi
grep -q "^restored $db_b" "$tmp/out" || fail "other dump not tested"
[[ $(scratch) == 0 ]] || fail "scratch databases left after failure"

printf '%s users\n%s missing_table\n' "$db_a" "$db_b" >"$tmp/checks.txt"
export BACKUP_DATE=2026-12-27
if backup; then fail "failed restore test exits zero"; fi
[[ -s $BACKUP_ROOT/$BACKUP_DATE/$db_a.dump ]] || fail "plain dumps removed after failed restore test"
[[ -s $tmp/remote/daily/$(<"$BACKUP_ROOT/$BACKUP_DATE/.run")/$db_a.dump.age ]] || fail "not uploaded"
grep -q "chat_id=42" "$SINK" || fail "no alert"
grep -q "restore test" "$SINK" || fail "alert does not name the restore test"
grep -q 'bottest-token/sendMessage' "$SINK" || fail "wrong alert endpoint"

: >"$SINK"
if BACKUP_AGE_RECIPIENT="" backup; then fail "missing recipient accepted"; fi
grep -q "chat_id=42" "$SINK" || fail "no alert for bad configuration"

TELEGRAM_BOT_TOKEN="" BACKUP_AGE_RECIPIENT="" backup && fail "missing recipient accepted"
grep -q "Telegram is not configured" "$tmp/out" || fail "unset Telegram not logged"

if BACKUP_DATABASES="  " backup; then fail "empty database list accepted"; fi

cat >"$tmp/bin/pg_dump" <<'SHIM'
#!/usr/bin/env bash
kill -TERM "$PPID"
SHIM
: >"$SINK"
if backup; then fail "terminated run exits zero"; fi
grep -q "chat_id=42" "$SINK" || fail "no alert for a terminated run"

echo PASS
