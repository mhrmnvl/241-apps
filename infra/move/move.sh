#!/usr/bin/env bash
set -euo pipefail
shopt -s inherit_errexit
umask 077

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
infra=${MOVE_INFRA:-$here/..}
files=${MOVE_FILES:-$here}
folder=${MOVE_STATE:-/var/backups/241-apps/move}
prefix=${MOVE_DB_PREFIX:-}
old_project=${OLD_PROJECT:-241-apps}
new_project=${NEW_PROJECT:-241-apps-platform}
settings=${SETTINGS_DIR:-/etc/241-apps/services}
old_gateway=${OLD_GATEWAY:-http://127.0.0.1:8082/health/identity}
backup_root=${BACKUP_ROOT:-/var/backups/241-apps}
old_settings=${OLD_SETTINGS_DIR:-/srv/241-apps/infra/compose/env}
wait_seconds=${MOVE_WAIT:-300}
pg=${MOVE_PG:-sudo -n -u postgres}
export PYTHONDONTWRITEBYTECODE=1
export IMAGE_PREFIX=${IMAGE_PREFIX:-ghcr.io/mts241alikhlash/241-apps}
backup_unit=241-apps-backup.service
read -ra pg_words <<<"$pg"
read -ra backup <<<"${MOVE_BACKUP:-systemctl start $backup_unit}"
read -ra databases <<<"${MOVE_DATABASES:-identity academic student hr presence inventory portal admission assessment exam finance correspondence}"
guide=infra/move/README.md
copied_comment='241-apps move'
open_comment='241-apps open'

die() {
  echo "$*" >&2
  exit 1
}

note() {
  echo "$(date '+%F %T') $*" >>"$folder/log"
  echo "$*"
}

sql() {
  "${pg_words[@]}" psql -X -q -A -t -F '|' -v ON_ERROR_STOP=1 -v VERBOSITY=terse -d "$1"
}

quoted() {
  local db list=
  for db in "${databases[@]}"; do
    list+="${list:+, }'$prefix$db$1'"
  done
  echo "$list"
}

existing() {
  sql postgres <<<"SELECT datname, coalesce(shobj_description(oid, 'pg_database'), '') FROM pg_database
    WHERE datname IN ($(quoted ''), $(quoted _nest)) ORDER BY 1"
}

containers() {
  docker ps "$2" --filter "label=com.docker.compose.project=$1" --format '{{.Names}}'
}

copied() {
  grep -qs '"ok": true' "$folder/reports/$1.json"
}

state() {
  local found running nest=0 db
  found=$(existing)
  for db in "${databases[@]}"; do
    if grep -qx "$prefix$db|$open_comment" <<<"$found"; then
      echo open
      return
    fi
    grep -q "^$prefix${db}_nest|" <<<"$found" && nest=$((nest + 1))
  done
  if ((nest == 0)); then
    running=$(containers "$old_project" --no-trunc)
    if [[ -n $running ]]; then echo ready; else echo closed; fi
    return
  fi
  for db in "${databases[@]}"; do
    if ((nest < ${#databases[@]})) || ! copied "$db" || ! grep -qx "$prefix$db|$copied_comment" <<<"$found"; then
      echo copying
      return
    fi
  done
  running=$(containers "$new_project" --no-trunc)
  if [[ -e $folder/started && -n $running ]]; then echo started; else echo copied; fi
}

next_step() {
  case $1 in
    ready) echo "Next: check, trial or close." ;;
    closed) echo "Next: copy, or back." ;;
    copying) echo "The copy is not complete. Next: copy again, or back." ;;
    copied) echo "Next: start, or back." ;;
    started) echo "Next: the test list, then open or back." ;;
    open) echo "The new system is open. There is no way back with this script, see $guide." ;;
  esac
}

needs() {
  local now allowed
  now=$(state)
  for allowed in "$@"; do
    [[ $now == "$allowed" ]] && return
  done
  die "Refused: the state is '$now'. $(next_step "$now")"
}

confirm() {
  local answer=
  read -rp "Type the word '$1' to continue: " answer || true
  [[ $answer == "$1" ]] || die "Not '$1'. Nothing was changed."
}

as_code_owner() {
  if [[ -O $infra ]]; then
    "$@"
  else
    sudo -n -H -u "$(stat -L -c %U "$infra")" env "IMAGE_PREFIX=$IMAGE_PREFIX" "SETTINGS_DIR=$settings" "$@"
  fi
}

load_tags() {
  local tags
  tags=$(as_code_owner bash "$infra/scripts/image-tags.sh")
  set -a
  eval "$tags"
  set +a
}

image() {
  local tag="${1^^}_SERVICE_TAG"
  echo "$IMAGE_PREFIX/$1-service:${!tag:?}"
}

address() {
  local line
  line=$(grep -m1 '^DATABASE_URL=' "$settings/$1-service.env") || die "$settings/$1-service.env has no DATABASE_URL"
  line=${line#DATABASE_URL=}
  line=${line#[\"\']}
  line=${line%[\"\']}
  sed -E 's#^(.*@)[^@:/]+#\1127.0.0.1#' <<<"$line"
}

copy_db() {
  local db=$1 source=$2 target=$3
  shift 3
  MIGRATE_URL=$(address "$db") python3 "$here/copy_db.py" --database "$db" --source "$source" --target "$target" \
    --files "$files" --pg "$pg" --migrate "docker run --rm --network host -e DATABASE_URL $(image "$db") --migrate" "$@"
}

connected() {
  sql postgres <<<"SELECT datname, usename, coalesce(nullif(application_name, ''), '-'), coalesce(client_addr::text, 'local'), count(*)
    FROM pg_stat_activity WHERE backend_type = 'client backend' AND datname IN ($(quoted "$1"))
    GROUP BY 1, 2, 3, 4 ORDER BY 1, 2, 3, 4"
}

nobody_connected() {
  local who
  who=$(connected '')
  [[ -z $who ]] || die "Still connected (database|user|program|address|connections):"$'\n'"$who"
}

last_backup() {
  local db file day
  note "last backup"
  day=$(TZ=Asia/Jakarta date +%F)
  : >"$folder/backup_start"
  "${backup[@]}" || die "The last backup failed. Nothing was renamed. Run copy again, or back."
  for db in "${databases[@]}"; do
    file="$backup_root/$day/$prefix$db.dump.age"
    [[ -s $file && $file -nt $folder/backup_start ]] ||
      die "$file is not from this backup: missing, empty or older. Nothing was renamed. Look at the ExecStart of $backup_unit, see $guide."
  done
}

check_images() {
  local name names failed=0
  names=$(docker compose -p "$new_project" -f "$infra/compose/compose.yaml" config --images) || names=""
  if [[ -z $names ]]; then
    echo "the list of images cannot be read"
    return 1
  fi
  while read -r name; do
    if ! docker image inspect "$name" >/dev/null 2>&1; then
      echo "missing image: $name"
      failed=1
    fi
  done <<<"$names"
  return "$failed"
}

check_disk() {
  local used free place
  used=$(sql postgres <<<"SELECT coalesce(sum(pg_database_size(datname)), 0) / 1048576 FROM pg_database WHERE datname IN ($(quoted ''))")
  used=${used%.*}
  place=$(sql postgres <<<'SHOW data_directory')
  [[ -d $place ]] || place=/
  free=$(df --output=avail -BM "$place" | tr -dc '0-9\n' | tail -1)
  echo "disk: ${free} MB free, the old databases use ${used} MB"
  ((free >= used * 3)) || {
    echo "not enough disk: at least $((used * 3)) MB are needed"
    return 1
  }
}

check_layouts() {
  local old new
  [[ " ${databases[*]} " == *" academic "* && " ${databases[*]} " == *" assessment "* ]] || return 0
  old=$(sql "${prefix}assessment" <<<'SELECT count(*) FROM rapor_format_subject_layouts')
  new=$(sql "${prefix}academic" <<<'SELECT count(*) FROM grade_subject_layouts')
  echo "subject layouts: $old in assessment, $new in academic"
  ((new >= old)) || {
    echo "academic has fewer subject layouts than assessment"
    return 1
  }
}

run_check() {
  local db problems=0 who
  needs ready closed
  load_tags
  python3 "$infra/scripts/write-env.py" --check --old "$old_settings" --new "$settings" || problems=1
  check_images || problems=1
  check_disk || problems=1
  check_layouts || problems=1
  for db in "${databases[@]}"; do
    copy_db "$db" "$prefix$db" "$prefix${db}_new" --check || problems=1
  done
  echo "last backup: $(systemctl show --property=ExecStart "$backup_unit" || true)"
  who=$(connected '')
  echo "connected now: ${who:-nobody}"
  ((problems == 0)) || die "The check found problems. Nothing was changed."
  echo "The check found no problem."
}

drop_trial() {
  local db=$1 comment
  docker rm -f "move-trial-$db" >/dev/null 2>&1 || true
  comment=$(sql postgres <<<"SELECT shobj_description(oid, 'pg_database') FROM pg_database WHERE datname = '$prefix${db}_trial'")
  [[ $comment != "$copied_comment" ]] || sql postgres <<<"DROP DATABASE \"$prefix${db}_trial\" WITH (FORCE)"
}

answers() {
  local url=$1 end=$((SECONDS + wait_seconds))
  until curl -fsS -m 5 -o /dev/null "$url" 2>/dev/null; do
    ((SECONDS < end)) || return 1
    sleep 1
  done
}

try_service() {
  local db=$1 port env="$folder/trial/env"
  sed -nE "s/^([A-Za-z_][A-Za-z0-9_]*)=(['\"]?)(.*)\2\$/\1=\3/p" "$settings/$db-service.env" >"$env"
  port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
  DATABASE_URL=$(address "$db" | sed -E "s#/[^/?]*(\?|\$)#/$prefix${db}_trial\1#") \
    docker run -d --name "move-trial-$db" --network host --env-file "$env" \
    -e DATABASE_URL -e PORT="$port" -e ENABLE_BACKGROUND_JOBS=false "$(image "$db")" >/dev/null || {
    rm "$env"
    return 1
  }
  rm "$env"
  answers "http://127.0.0.1:$port/health"
}

run_trial() {
  local db table='' problems=0 report
  trying=''
  needs ready closed
  load_tags
  mkdir -p "$folder/trial"
  trap '[[ -z $trying ]] || drop_trial "$trying"' EXIT
  for db in "${databases[@]}"; do
    trying=$db
    report="$folder/trial/$db.json"
    if ! copy_db "$db" "$prefix$db" "$prefix${db}_trial" --report "$report"; then
      table+="$db: the copy FAILED"$'\n'
      problems=1
    elif ! try_service "$db"; then
      table+="$db: $(seconds "$report") s, the service did not answer"$'\n'
      problems=1
    else
      table+="$db: $(seconds "$report") s, the service answers"$'\n'
    fi
    drop_trial "$db"
    trying=
  done
  printf '\n%s' "$table"
  ((problems == 0)) || die "The trial found problems. The old system was not changed."
}

seconds() {
  sed -n 's/^  "seconds": \([0-9.]*\).*/\1/p' "$1"
}

run_close() {
  local running
  needs ready
  rm -f "$folder/backup"
  bash "$infra/host/maintenance.sh" on
  running=$(containers "$old_project" --no-trunc)
  { cat "$folder/containers" 2>/dev/null || true; echo "$running"; } | sort -u >"$folder/containers.new"
  mv "$folder/containers.new" "$folder/containers"
  mapfile -t names <<<"$running"
  docker stop "${names[@]}" >/dev/null
  note "closed: ${#names[@]} containers stopped"
  next_step closed
}

run_copy() {
  local db found problems=0
  needs closed copying
  load_tags
  found=$(existing)
  nobody_connected
  if ! grep -q '_nest|' <<<"$found"; then
    if [[ ! -e $folder/backup ]]; then
      last_backup
      nobody_connected
      touch "$folder/backup"
    fi
    mkdir -p "$folder/totals"
    for db in "${databases[@]}"; do
      sql "$prefix$db" <"$files/totals/$db.sql" >"$folder/totals/$db.txt"
    done
    echo "totals written to $folder/totals"
  fi
  for db in "${databases[@]}"; do
    grep -q "^$prefix${db}_nest|" <<<"$found" ||
      sql postgres <<<"ALTER DATABASE \"$prefix$db\" RENAME TO \"$prefix${db}_nest\""
  done
  note "copy started"
  mkdir -p "$folder/reports"
  for db in "${databases[@]}"; do
    copied "$db" && grep -qx "$prefix$db|$copied_comment" <<<"$found" && continue
    rm -f "$folder/reports/$db.json"
    copy_db "$db" "$prefix${db}_nest" "$prefix$db" --report "$folder/reports/$db.json" || problems=1
  done
  echo
  python3 "$here/show_reports.py" "$folder/reports" "${databases[@]}"
  ((problems == 0)) || die "The copy is not complete. Decide: copy again, or back."
  note "copy finished"
  next_step copied
}

run_start() {
  needs copied started
  rm -f "$folder/started"
  as_code_owner bash "$infra/scripts/deploy.sh" || die "The new system did not start. The maintenance page stays on. Next: start again, or back."
  touch "$folder/started"
  note "started"
  next_step started
}

run_open() {
  local db name
  needs started
  confirm buka
  for db in "${databases[@]}"; do
    echo "COMMENT ON DATABASE \"$prefix$db\" IS '$open_comment';"
  done | sql postgres
  bash "$infra/host/maintenance.sh" off
  note "open"
  while read -r name; do
    [[ -z $name ]] || docker rm "$name" >/dev/null || echo "not removed: $name"
  done <"$folder/containers"
  next_step open
}

healthy() {
  local name status end=$((SECONDS + wait_seconds))
  for name in "$@"; do
    while :; do
      status=$(docker inspect -f '{{if .State.Health}}{{.State.Health.Status}}{{else}}{{.State.Status}}{{end}}' "$name")
      [[ $status == healthy || $status == running ]] && break
      ((SECONDS < end)) || {
        echo "$name is $status" >&2
        return 1
      }
      sleep 1
    done
  done
}

run_back() {
  local db found stamp name names=()
  [[ $(state) == ready && -e $folder/containers ]] || needs closed copying copied started
  confirm kembali
  mapfile -t names < <(containers "$new_project" --no-trunc)
  ((${#names[@]} == 0)) || docker stop "${names[@]}" >/dev/null
  stamp=$(date +%Y%m%d%H%M%S)
  found=$(existing)
  for db in "${databases[@]}"; do
    grep -q "^$prefix${db}_nest|" <<<"$found" || continue
    if grep -q "^$prefix$db|" <<<"$found"; then
      grep -qx "$prefix$db|$copied_comment" <<<"$found" || die "$prefix$db was not made by this move and is not renamed"
      sql postgres <<<"SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '$prefix$db'" >/dev/null
      sql postgres <<<"ALTER DATABASE \"$prefix$db\" RENAME TO \"$prefix${db}_failed_$stamp\""
      echo "$prefix$db is now $prefix${db}_failed_$stamp"
    fi
    sql postgres <<<"ALTER DATABASE \"$prefix${db}_nest\" RENAME TO \"$prefix$db\""
  done
  if [[ -s $folder/containers ]]; then
    mapfile -t names < <(grep . "$folder/containers")
  else
    mapfile -t names < <(containers "$old_project" --all)
  fi
  ((${#names[@]} > 0)) || die "No container of $old_project was found. The maintenance page stays on."
  docker start "${names[@]}" >/dev/null || die "The old system did not start. The maintenance page stays on. Next: back again."
  healthy "${names[@]}" || die "The old system is not healthy yet. The maintenance page stays on. Look at the logs. Next: back again."
  answers "$old_gateway" || die "The old system does not answer at $old_gateway. The maintenance page stays on. Look at the logs. Next: back again."
  bash "$infra/host/maintenance.sh" off
  mkdir "$folder/back_$stamp"
  for name in containers backup backup_start totals reports started; do
    [[ ! -e $folder/$name ]] || mv "$folder/$name" "$folder/back_$stamp/"
  done
  note "back: the old system runs"
}

run_status() {
  local now
  now=$(state)
  echo "state: $now"
  echo "maintenance: $(bash "$infra/host/maintenance.sh" status 2>&1 || true)"
  echo "containers: $(containers "$old_project" --no-trunc | grep -c . || true) old, $(containers "$new_project" --no-trunc | grep -c . || true) new"
  existing | sed 's/|/: /'
  [[ ! -d $folder/reports ]] || python3 "$here/show_reports.py" "$folder/reports" "${databases[@]}"
  next_step "$now"
}

command=${1:-}
case $command in
  status | check | trial | close | copy | start | open | back) ;;
  *) die "usage: move.sh status | check | trial | close | copy | start | open | back" ;;
esac
install -d -m 700 "$folder"
exec 9>"$folder/lock"
flock -n 9 || die "Another move.sh is running."
"run_$command"
