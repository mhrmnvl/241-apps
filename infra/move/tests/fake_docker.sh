#!/usr/bin/env bash
set -euo pipefail

say() {
  echo "$*" >>"$FAKE/calls"
}

psql() {
  "$REAL_DOCKER" exec -i "$MOVE_TEST_CONTAINER" psql -U mts241 -X -q -A -t -v ON_ERROR_STOP=1 -d "$1"
}

database() {
  local url=${DATABASE_URL%%\?*}
  echo "${url##*/}"
}

case $1 in
  ps)
    project=${4##*=}
    for file in "$FAKE"/containers/*; do
      [[ -e $file ]] || continue
      read -r owner status <"$file"
      [[ $owner == "$project" ]] || continue
      [[ $2 == --all || $status == running ]] && basename "$file"
    done
    ;;
  stop | start | rm)
    action=$1
    shift
    [[ ${1:-} != -f ]] || shift
    say "$action $*"
    for name in "$@"; do
      file="$FAKE/containers/$name"
      [[ -e $file ]] || exit 1
      read -r owner status <"$file"
      case $action in
        stop) echo "$owner exited" >"$file" ;;
        start)
          [[ ! -e $FAKE/broken_start || $name != old-identity ]] || exit 1
          echo "$owner running" >"$file"
          ;;
        rm)
          [[ ! -e $FAKE/$name.pid ]] || kill "$(cat "$FAKE/$name.pid")"
          rm "$file"
          ;;
      esac
    done
    ;;
  inspect) if grep -qsx "$4" "$FAKE/unhealthy"; then echo starting; else echo healthy; fi ;;
  image) [[ ! -e $FAKE/missing ]] || [[ $3 != "$(cat "$FAKE/missing")" ]] ;;
  compose) printf '%s\n' "registry/identity-service:0123456789abcdef" "registry/hr-web:0123456789abcdef" ;;
  run)
    db=$(database)
    [[ $DATABASE_URL == *@127.0.0.1:* ]] || exit 1
    if [[ $2 == --rm ]]; then
      if [[ -e $FAKE/kill && $db == "$(cat "$FAKE/kill")" ]]; then
        rm "$FAKE/kill"
        kill -9 -- "-$(ps -o pgid= $$ | tr -d ' ')"
      fi
      [[ $(psql "$db" <<<"SELECT to_regclass('public.items') IS NULL") == f ]] || psql "$db" <"$FAKE/new.sql"
    else
      name=$4
      port=$(printf '%s\n' "$@" | sed -n 's/^PORT=//p')
      grep -qx 'QUOTED=a b' "$8" && ! grep -q '^#' "$8" || exit 1
      say "trial $db $(psql "$db" <<<'SELECT count(*) FROM items')"
      echo "trial running" >"$FAKE/containers/$name"
      [[ -e $FAKE/silent && $name == "$(cat "$FAKE/silent")" ]] || {
        python3 -m http.server "$port" --bind 127.0.0.1 --directory "$FAKE/www" >/dev/null 2>&1 &
        echo $! >"$FAKE/$name.pid"
      }
    fi
    ;;
  *) exit 1 ;;
esac
