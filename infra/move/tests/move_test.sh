#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
all="identity academic student hr presence inventory portal admission assessment exam finance correspondence"
scenarios=(whole_way check_stops trial_leaves_nothing killed_in_the_seventh back_from_every_state second_move)
REAL_DOCKER=$(command -v docker)
export REAL_DOCKER MOVE_TEST_CONTAINER="${MOVE_TEST_CONTAINER:-241-apps-postgres-1}"

fail() {
  echo "FAIL: $1" >&2
  tail -25 "$FAKE/out" >&2
  exit 1
}

sql() {
  "$REAL_DOCKER" exec -i "$MOVE_TEST_CONTAINER" psql -U mts241 -X -q -A -t -v ON_ERROR_STOP=1 -d "$1"
}

names() {
  sql postgres <<<"SELECT datname FROM pg_database WHERE starts_with(datname, '$MOVE_DB_PREFIX') ORDER BY 1"
}

clean() {
  local db
  names | sed 's/.*/DROP DATABASE IF EXISTS "&" WITH (FORCE);/' | sql postgres
  for db in "$FAKE"/*.pid; do
    [[ ! -e $db ]] || kill "$(cat "$db")" 2>/dev/null || true
  done
  rm -rf "$FAKE"
}

prepare() {
  local db
  export MOVE_DATABASES=$2 MOVE_DB_PREFIX="movetest_$$_$1_"
  FAKE=$(mktemp -d)
  export FAKE
  trap clean EXIT
  mkdir -p "$FAKE"/{bin,containers,www,settings,files/queries,files/totals,infra/host,infra/scripts,infra/compose}
  ln -s "$here/fake_docker.sh" "$FAKE/bin/docker"
  export PATH="$FAKE/bin:$PATH"
  touch "$FAKE/calls" "$FAKE/out" "$FAKE/www/health" "$FAKE/www/gateway" "$FAKE/infra/compose/compose.yaml"
  export MOVE_PG="$REAL_DOCKER exec -i -e PGUSER=mts241 $MOVE_TEST_CONTAINER"
  export MOVE_BACKUP="bash $FAKE/backup.sh" MOVE_STATE="$FAKE/state" MOVE_INFRA="$FAKE/infra" MOVE_FILES="$FAKE/files"
  export SETTINGS_DIR="$FAKE/settings" OLD_SETTINGS_DIR="$FAKE/old" IMAGE_PREFIX=registry MOVE_WAIT=5
  export BACKUP_ROOT="$FAKE/backups" OLD_GATEWAY="file://$FAKE/www/gateway"
  printf '#!/bin/sh\necho "ExecStart={ path=/opt/backup.sh }"\n' >"$FAKE/bin/systemctl"
  chmod +x "$FAKE/bin/systemctl"
  cat >"$FAKE/backup.sh" <<'SCRIPT'
echo backup >>"$FAKE/calls"
[[ ! -e $FAKE/broken_backup ]] || exit 1
[[ ! -e $FAKE/other_backup ]] || exit 0
day=$BACKUP_ROOT/$(TZ=Asia/Jakarta date +%F)
mkdir -p "$day"
for db in $MOVE_DATABASES; do
  echo dump >"$day/$MOVE_DB_PREFIX$db.dump.age"
done
[[ ! -e $FAKE/empty_backup ]] || : >"$day/$MOVE_DB_PREFIX$(cat "$FAKE/empty_backup").dump.age"
{
  [[ ! -e $FAKE/late ]] || "$REAL_DOCKER" exec "$MOVE_TEST_CONTAINER" psql -U mts241 -d "${MOVE_DB_PREFIX}exam" \
    -c "SET application_name = 'late'" -c 'SELECT pg_sleep(600)'
} >/dev/null 2>&1 </dev/null 9>&- &
until [[ ! -e $FAKE/late ]] || "$REAL_DOCKER" exec "$MOVE_TEST_CONTAINER" psql -U mts241 -d postgres -At \
  -c "SELECT 1 FROM pg_stat_activity WHERE application_name = 'late' AND datname = '${MOVE_DB_PREFIX}exam'" | grep -q 1; do sleep 0.2; done
SCRIPT
  cat >"$FAKE/infra/host/maintenance.sh" <<'SCRIPT'
case $1 in
  status) if [[ -e $FAKE/maintenance ]]; then echo on; else echo off; fi; exit ;;
  on) touch "$FAKE/maintenance" ;;
  off) rm "$FAKE/maintenance" ;;
esac
echo "maintenance $1" >>"$FAKE/calls"
SCRIPT
  cat >"$FAKE/infra/scripts/deploy.sh" <<'SCRIPT'
echo deploy >>"$FAKE/calls"
[[ ! -e $FAKE/broken_deploy ]] || exit 1
for name in identity-service hr-web; do
  echo "241-apps-platform running" >"$FAKE/containers/new-$name"
done
SCRIPT
  echo 'import sys; sys.exit(__import__("os").path.exists(__import__("os").environ["FAKE"] + "/bad_settings"))' \
    >"$FAKE/infra/scripts/write-env.py"
  for db in $all; do
    echo "${db^^}_SERVICE_TAG=0123456789abcdef"
    echo "postgresql://mts241:pa%40ss@db.internal:5432/$db?schema=public" |
      sed 's/^/DATABASE_URL="/; s/$/"/' >"$FAKE/settings/$db-service.env"
    printf "# note\nQUOTED='a b'\n" >>"$FAKE/settings/$db-service.env"
    echo "SELECT 'rounded' AS kind, 'whole number' AS query, 'items' AS t, id FROM items WHERE amount <> trunc(amount);" \
      >"$FAKE/files/queries/$db.sql"
    echo "SELECT 'items', sum(amount)::numeric(20,2) FROM items;" >"$FAKE/files/totals/$db.sql"
  done | sed 's/^/echo /' >"$FAKE/infra/scripts/image-tags.sh"
  python3 - "$all" >"$FAKE/files/rules.json" <<'SCRIPT'
import json, sys
print(json.dumps({db: {"migrations": ["1_init"], "skipTables": {"rapor_format_subject_layouts": "moved"}}
                  for db in sys.argv[1].split()}))
SCRIPT
  echo 'CREATE TABLE items (id uuid PRIMARY KEY, amount bigint);
    CREATE TABLE grade_subject_layouts (id int PRIMARY KEY);' >"$FAKE/new.sql"
  sql postgres <<<"CREATE DATABASE \"${MOVE_DB_PREFIX}template\" TEMPLATE template0"
  sql "${MOVE_DB_PREFIX}template" <<<"CREATE TABLE _prisma_migrations (migration_name text, finished_at timestamptz, rolled_back_at timestamptz);
    INSERT INTO _prisma_migrations VALUES ('1_init', now(), NULL);
    CREATE TABLE items (id uuid PRIMARY KEY, amount numeric(15,2));
    INSERT INTO items SELECT gen_random_uuid(), n * 1000 FROM generate_series(1, 3) n;
    CREATE TABLE rapor_format_subject_layouts (id int PRIMARY KEY);
    CREATE TABLE grade_subject_layouts (id int PRIMARY KEY);
    INSERT INTO rapor_format_subject_layouts VALUES (1), (2);
    INSERT INTO grade_subject_layouts VALUES (1), (2);"
  for db in $2; do
    echo "CREATE DATABASE \"$MOVE_DB_PREFIX$db\" TEMPLATE \"${MOVE_DB_PREFIX}template\";"
  done | sql postgres
  sql postgres <<<"DROP DATABASE \"${MOVE_DB_PREFIX}template\""
  echo "241-apps running" | tee "$FAKE/containers/old-identity" >"$FAKE/containers/old-gateway"
  echo "241-apps exited" >"$FAKE/containers/old-by-hand"
  echo "other running" >"$FAKE/containers/rdm"
}

move() {
  bash "$here/../move.sh" "$@" >"$FAKE/out" 2>&1
}

passes() {
  move "$@" || fail "$* should pass"
}

refuses() {
  local text=$1
  shift
  ! move "$@" || fail "$* should be refused"
  grep -qF -- "$text" "$FAKE/out" || fail "$* does not say: $text"
}

has() {
  grep -qF -- "$1" "$FAKE/out" || fail "the output has no: $1"
}

same() {
  [[ $1 == "$2" ]] || fail "$3: expected '$2', found '$1'"
}

running() {
  grep -l running "$FAKE"/containers/* | xargs -n1 basename | sort | tr '\n' ' '
}

snapshot() {
  names
  running
  grep . "$FAKE"/containers/*
  [[ ! -e $FAKE/maintenance ]] || echo maintenance
}

content() {
  local db
  for db in $MOVE_DATABASES; do
    sql "$MOVE_DB_PREFIX$db" <<<"SELECT '$db', pg_typeof(amount), id, amount FROM items ORDER BY id"
  done
}

nothing_changed() {
  same "$(snapshot)" "$before" "$1"
}

whole_way() {
  local sleeping="SELECT pid FROM pg_stat_activity WHERE application_name = 'forgotten' AND query LIKE '%pg_sleep%' AND datname LIKE 'movetest_$$_%'"
  prepare way "identity exam finance"
  refuses "Next: check, trial or close" copy
  refuses "Next: check, trial or close" start
  refuses "Next: check, trial or close" open
  refuses "Next: check, trial or close" back
  passes check
  has "last backup: ExecStart={ path=/opt/backup.sh }"
  same "$(cat "$FAKE/calls")" "" "calls after check"
  passes close
  refuses "Next: copy, or back" close
  refuses "Next: copy, or back" start
  touch "$FAKE/broken_backup"
  refuses "The last backup failed" copy
  same "$(names | grep -c _nest || true)" 0 "renamed after a broken backup"
  rm "$FAKE/broken_backup"
  touch "$FAKE/other_backup"
  refuses "identity.dump.age is not from this backup" copy
  rm "$FAKE/other_backup"
  echo exam >"$FAKE/empty_backup"
  refuses "exam.dump.age is not from this backup" copy
  rm "$FAKE/empty_backup"
  touch "$FAKE/other_backup"
  refuses "identity.dump.age is not from this backup" copy
  rm "$FAKE/other_backup"
  same "$(names | grep -c _nest || true)" 0 "renamed without a good backup"
  sql "${MOVE_DB_PREFIX}exam" <<<"SET application_name = 'forgotten'; SELECT pg_sleep(600)" >/dev/null 2>&1 &
  until [[ -n $(sql postgres <<<"$sleeping") ]]; do sleep 0.2; done
  refuses "forgotten" copy
  same "$(names | grep -c _nest || true)" 0 "renamed with a connection"
  same "$(grep -c backup "$FAKE/calls")" 4 "backups before the connection was closed"
  sql postgres <<<"SELECT pg_terminate_backend(pid) FROM ($sleeping) x" >/dev/null
  wait || true
  touch "$FAKE/late"
  refuses "|late|" copy
  same "$(names | grep -c _nest || true)" 0 "renamed with a connection from during the backup"
  rm "$FAKE/late"
  sql postgres <<<"SELECT pg_terminate_backend(pid) FROM (${sleeping/forgotten/late}) x" >/dev/null
  passes copy
  has "identity"
  same "$(grep -c ' ok$' "$FAKE/out")" 3 "databases that are ok"
  same "$(cat "$FAKE/state/totals/finance.txt")" "items|6000.00" "written totals"
  same "$(names | grep -c '_nest$')" 3 "old databases"
  refuses "Next: start, or back" copy
  refuses "Next: start, or back" open
  touch "$FAKE/broken_deploy"
  refuses "The new system did not start" start
  refuses "Next: start, or back" open
  rm "$FAKE/broken_deploy"
  passes start
  same "$(tail -1 "$FAKE/calls")" deploy "the page stays on after start"
  refuses "Nothing was changed" open <<<"iya"
  [[ -e $FAKE/maintenance ]] || fail "a wrong word opened the site"
  passes open <<<"buka"
  same "$(tr '\n' ',' <"$FAKE/calls")" \
    "maintenance on,stop old-gateway old-identity,backup,backup,backup,backup,backup,backup,deploy,deploy,maintenance off,rm old-gateway,rm old-identity," "order"
  same "$(running)" "new-hr-web new-identity-service rdm " "running containers"
  [[ -e $FAKE/containers/old-by-hand ]] || fail "a container that was stopped before is gone"
  same "$(content | cut -d'|' -f2 | sort -u)" bigint "type of the amounts"
  refuses "infra/move/README.md" back <<<"kembali"
  refuses "infra/move/README.md" copy
  ! MOVE_PG=false move back <<<"kembali" || fail "back without an answer of the databases"
  same "$(running)" "new-hr-web new-identity-service rdm " "running when the databases did not answer"
  rm -r "$FAKE/state"
  touch "$FAKE/maintenance"
  refuses "infra/move/README.md" copy
  refuses "infra/move/README.md" back <<<"kembali"
  same "$(stat -c %a "$FAKE/state")" 700 "mode of the state folder"
}

check_stops() {
  local before
  prepare check "academic assessment"
  before=$(snapshot)
  sql "${MOVE_DB_PREFIX}academic" <<<'DELETE FROM grade_subject_layouts WHERE id = 1'
  refuses "fewer subject layouts" check
  nothing_changed "after check"
  sql "${MOVE_DB_PREFIX}academic" <<<'INSERT INTO grade_subject_layouts VALUES (1)'
  passes check
  echo "registry/hr-web:0123456789abcdef" >"$FAKE/missing"
  refuses "missing image: registry/hr-web" check
  rm "$FAKE/missing"
  touch "$FAKE/bad_settings"
  refuses "found problems" check
  rm "$FAKE/bad_settings"
  sql "${MOVE_DB_PREFIX}assessment" <<<'UPDATE items SET amount = 12.50 WHERE amount = 1000'
  refuses "rounded: whole number, items: 1" check
  nothing_changed "after all checks"
  same "$(cat "$FAKE/calls")" "" "calls"
}

trial_leaves_nothing() {
  local before
  prepare trial "student exam portal"
  sql "${MOVE_DB_PREFIX}exam" <<<'UPDATE items SET amount = 12.50 WHERE amount = 1000'
  before=$(snapshot && content)
  echo move-trial-portal >"$FAKE/silent"
  MOVE_WAIT=2 refuses "exam: the copy FAILED" trial
  has "student: "
  has "s, the service answers"
  has "s, the service did not answer"
  same "$(snapshot && content)" "$before" "after trial"
  same "$(grep trial "$FAKE/calls" | head -1)" "trial ${MOVE_DB_PREFIX}student_trial 3" "database of the service"
  [[ ! -e $FAKE/maintenance ]] || fail "trial closed the site"
  sql "${MOVE_DB_PREFIX}exam" <<<'UPDATE items SET amount = 1000 WHERE amount = 12.50'
  before=$(snapshot && content)
  : >"$FAKE/silent"
  passes trial
  same "$(grep -c 's, the service answers' "$FAKE/out")" 3 "services that answer"
  same "$(snapshot && content)" "$before" "after a good trial"
}

killed_in_the_seventh() {
  local before
  prepare killed "$all"
  before=$(content)
  passes close
  echo "${MOVE_DB_PREFIX}portal" >"$FAKE/kill"
  ! setsid -w bash "$here/../move.sh" copy >"$FAKE/out" 2>&1 || fail "copy was not killed"
  [[ ! -e $FAKE/kill ]] || fail "copy did not reach portal"
  refuses "Next: copy again, or back" start
  passes copy
  same "$(grep -c ' ok$' "$FAKE/out")" 12 "databases that are ok"
  passes back <<<"kembali"
  same "$(content)" "$before" "content after back"
  same "$(names | grep -c _failed_)" 12 "kept new databases"
  same "$(running)" "old-gateway old-identity rdm " "running containers"
}

back_from_every_state() {
  local before
  prepare back "academic assessment"
  before=$(content)
  passes close
  refuses "Nothing was changed" back <<<"tidak"
  same "$(running)" "rdm " "running after a wrong word"
  touch "$FAKE/broken_start"
  refuses "The old system did not start" back <<<"kembali"
  same "$(running)" "old-gateway rdm " "running after a broken back"
  [[ -e $FAKE/maintenance ]] || fail "a broken back opened the site"
  rm "$FAKE/broken_start"
  passes back <<<"kembali"
  same "$(running)" "old-gateway old-identity rdm " "running after close and back"
  [[ ! -e $FAKE/maintenance ]] || fail "the page is still on"
  refuses "Next: check, trial or close" back <<<"kembali"

  echo "SELECT 1 WHERE false;" >"$FAKE/files/queries/assessment.sql"
  sql "${MOVE_DB_PREFIX}assessment" <<<'UPDATE items SET amount = 1000.40 WHERE amount = 1000'
  passes close
  refuses "The copy is not complete" copy
  has "  stopped: "
  refuses "Next: copy again, or back" start
  sql postgres <<<"CREATE DATABASE \"${MOVE_DB_PREFIX}assessment_making\""
  passes back <<<"kembali"
  sql "${MOVE_DB_PREFIX}assessment" <<<'UPDATE items SET amount = 1000 WHERE amount = 1000.40'
  same "$(content)" "$before" "content after a broken copy"

  passes close
  passes copy
  rm -r "$FAKE/state"
  passes back <<<"kembali"
  same "$(content)" "$before" "content after copy"
  passes close
  passes copy
  passes start
  passes back <<<"kembali"
  same "$(content)" "$before" "content after start"
  grep -q running "$FAKE/containers/old-gateway" || fail "the old gateway does not run"
  ! grep -q running "$FAKE/containers/new-hr-web" || fail "the new system still runs"
  passes status
  has "state: ready"
}

second_move() {
  prepare second "identity exam"
  passes close
  passes copy
  echo old-identity >"$FAKE/unhealthy"
  MOVE_WAIT=1 refuses "The old system is not healthy yet" back <<<"kembali"
  [[ -e $FAKE/maintenance ]] || fail "an unhealthy old system was opened"
  rm "$FAKE/unhealthy" "$FAKE/www/gateway"
  MOVE_WAIT=1 refuses "The old system does not answer" back <<<"kembali"
  [[ -e $FAKE/maintenance ]] || fail "an old system that does not answer was opened"
  touch "$FAKE/www/gateway"
  bash "$FAKE/infra/host/maintenance.sh" off
  passes close
  passes copy
  same "$(grep -c backup "$FAKE/calls")" 2 "backups of two moves"
}

one() {
  local log
  log=$(mktemp)
  if bash "$0" "$1" >"$log" 2>&1; then
    echo "ok $1"
  else
    echo "FAILED $1"
    cat "$log"
    touch "$failed"
  fi
  rm "$log"
}

case ${1:-} in
  whole_way) whole_way ;;
  check_stops) check_stops ;;
  trial_leaves_nothing) trial_leaves_nothing ;;
  killed_in_the_seventh) killed_in_the_seventh ;;
  back_from_every_state) back_from_every_state ;;
  second_move) second_move ;;
  *)
    failed=$(mktemp -u)
    for scenario in "${scenarios[@]}"; do
      while (($(jobs -rp | wc -l) >= ${MOVE_TEST_JOBS:-3})); do wait -n; done
      one "$scenario" &
    done
    wait
    if [[ -e $failed ]]; then
      rm "$failed"
      exit 1
    fi
    echo "move_test: ${#scenarios[@]} scenarios passed"
    ;;
esac
