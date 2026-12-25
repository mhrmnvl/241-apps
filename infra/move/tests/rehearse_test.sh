#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work=$(mktemp -d)
exec 3>&2
export REHEARSAL_DIR=$work/rehearsal REHEARSAL_INFRA=$work/infra REHEARSAL_DATABASES="identity academic student hr"
export REHEARSAL_OLD_SERVICES="identity" REHEARSAL_NEW_SERVICES="identity"
export REHEARSAL_PG_PORT=5460 REHEARSAL_DOOR_PORT=8470 REHEARSAL_SITE_PORT=8471

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

same() {
  [[ $1 == "$2" ]] || fail "$3: expected '$2', got '$1'"
}

rehearse() {
  [[ -z ${REHEARSE_TIMES:-} ]] || echo "$SECONDS s: $1" >&3
  bash "$here/../rehearse.sh" "$@"
}

passes() {
  rehearse "$@" >"$work/out" 2>&1 || {
    tail -20 "$work/out" >&2
    fail "$1 ended with an error"
  }
}

refuses() {
  local text=$1
  shift
  ! rehearse "$@" >"$work/out" 2>&1 || fail "$1 should be refused"
  grep -qF "$text" "$work/out" || fail "$1 does not say '$text': $(tail -3 "$work/out")"
}

query() {
  docker exec -i rehearsal-postgres psql -U mts241 -X -q -A -t -v ON_ERROR_STOP=1 -d "$1"
}

mine() {
  docker ps -aq --filter name='^rehearsal-' --filter name='^old-' --filter name='^new-'
}

[[ -z $(mine) ]] || fail "a rehearsal is in use on this machine"
finish() {
  local code=$?
  if [[ -d $REHEARSAL_DIR ]]; then
    ((code == 0)) || docker logs --tail 5 new-identity 2>&1 || true
    basename "$REHEARSAL_DIR" | rehearse down >/dev/null 2>&1 || true
  fi
  rm -rf "$work"
  exit "$code"
}
trap finish EXIT

mkdir -p "$work/infra/compose" "$work/infra/scripts" "$work/infra/host"
cat >"$work/infra/scripts/image-tags.sh" <<'END'
echo IDENTITY_SERVICE_TAG=1.24-alpine
END
cat >"$work/infra/scripts/write-env.py" <<'END'
import pathlib
import shutil
import sys
old, new = (pathlib.Path(sys.argv[sys.argv.index(name) + 1]) for name in ("--old", "--new"))
new.mkdir(exist_ok=True)
for path in old.glob("*.env"):
    shutil.copy(str(path), str(new))
END
cat >"$work/infra/compose/compose.yaml" <<'END'
name: 241-apps-platform
services:
  identity-service:
    image: nginx:${IDENTITY_SERVICE_TAG:?}
    env_file: ${SETTINGS_DIR}/identity-service.env
    networks: [platform]
    ports: ['127.0.0.1:8082:80']
    mem_limit: 128m
    command:
      - sh
      - -c
      - |
        echo 'server { listen 3000; location = /sso/login { return 204; } location / { return 200; } }' >/etc/nginx/conf.d/default.conf
        exec nginx -g 'daemon off;'
  gateway:
    image: nginx:1.24-alpine
    networks: [platform]
    command:
      - sh
      - -c
      - |
        echo 'server { listen 8080; location / { return 200 "$$host$$request_uri"; } }' >/etc/nginx/conf.d/default.conf
        exec nginx -g 'daemon off;'
networks:
  platform:
    external: true
    name: 241-apps
END
echo '{"domain": "school.example", "apps": {"portal": {"host": "school.example"}, "hr": {"host": "hr.school.example"}}}' \
  >"$work/infra/hosts.json"
cat >"$work/infra/host/site.conf.in" <<'END'
server {
    listen 443 ssl http2;
    server_name @SERVER_NAMES@;
    include @CLOUDFLARE_ONLY@;
    ssl_certificate @CERTIFICATE@;
    ssl_certificate_key @CERTIFICATE_KEY@;
    proxy_set_header Host $host;
    location / { proxy_pass http://127.0.0.1:8082; }
}
END
echo page >"$work/infra/host/maintenance.html"

others=$(docker ps -q | sort)
REHEARSAL_DIR=$here/kept refuses "inside a Git repository" samples
[[ ! -e $here/kept ]] || fail "a folder was made in the repository"
mkdir "$work/other"
echo mine >"$work/other/file"
REHEARSAL_DIR=$work/other refuses "holds other files" down <<<other
same "$(ls -A "$work/other")" file "files in a folder that is not a rehearsal"

passes samples
same "$(stat -c %a "$REHEARSAL_DIR")" 700 "mode of the folder"
same "$(query identity <<<'SELECT count(*) FROM users')" 5 "made-up users"

age-keygen -o "$work/key" 2>"$work/public"
mkdir "$work/backup"
for db in $REHEARSAL_DATABASES; do
  docker exec rehearsal-postgres pg_dump -U mts241 --format=custom "$db" |
    age -r "$(sed 's/.*: //' "$work/public")" -o "$work/backup/$db.dump.age"
done
(cd "$work/backup" && sha256sum -- *.dump.age >SHA256SUMS)
query postgres <<<"CREATE DATABASE leak"
query leak <<<"CREATE TABLE people (name text CHECK (current_setting('application_name') <> 'pg_restore'));
  INSERT INTO people VALUES ('Santri Rahasia')"
cp -r "$work/backup" "$work/leak"
docker exec rehearsal-postgres pg_dump -U mts241 --format=custom leak |
  age -r "$(sed 's/.*: //' "$work/public")" >"$work/leak/hr.dump.age"
(cd "$work/leak" && sha256sum -- *.dump.age >SHA256SUMS)
refuses "violates check constraint" restore "$work/leak" "$work/key"
! grep -q Rahasia "$work/out" || fail "a failed restore prints a row"
query postgres <<<"DROP DATABASE leak"
query identity <<<"TRUNCATE users CASCADE"
passes restore "$work/backup" "$work/key"
same "$(query identity <<<'SELECT count(*) FROM users')" 5 "users after restore"
same "$(find "$REHEARSAL_DIR" -name '*.dump*' | wc -l)" 0 "readable dumps in the folder"
echo broken >>"$work/backup/hr.dump.age"
refuses "does not match SHA256SUMS" restore "$work/backup" "$work/key"
same "$(query identity <<<'SELECT count(*) FROM users')" 5 "users after a refused restore"

passes accounts
passes up-old
export REHEARSAL_MIGRATE="python3 $here/fake_migrate.py rehearsal-postgres $work/new/{db}"
for db in $REHEARSAL_DATABASES; do
  mkdir -p "$work/new/$db"
  PYTHONPATH="$here/.." python3 -c 'import pathlib, shutil, sys, compare_schemas
for path in compare_schemas.move_migrations(pathlib.Path(sys.argv[1]), sys.argv[2]):
    shutil.copy(path, sys.argv[3])' "$here/../../../services" "$db" "$work/new/$db"
done
passes up-new
same "$(query postgres <<<"SELECT count(*) FROM pg_database WHERE datname LIKE '%\_rust'")" 4 "new databases"

outside=(1.1.1.1 oauth2.googleapis.com api.resend.com)
for address in "${outside[@]}"; do
  docker exec rehearsal-door nc -w 3 "$address" 443 </dev/null >/dev/null 2>&1 || fail "this machine does not reach $address, so the isolation cannot be tested"
done
for name in old-identity new-identity; do
  docker exec "$name" wget -q -T 5 -O /dev/null http://identity-service:3000/health || fail "$name does not reach its own service"
  for address in "${outside[@]}"; do
    ! docker exec "$name" nc -w 3 "$address" 443 </dev/null >/dev/null 2>&1 || fail "$name reaches $address"
  done
  same "$(docker port "$name")" "" "ports of $name"
done

passes accounts
password=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["TEACHER"]["password"])' "$REHEARSAL_DIR/accounts.json")
same "$(stat -c %a "$REHEARSAL_DIR/accounts.json")" 600 "mode of the accounts"
! grep -qF "$password" "$work/out" || fail "the password is printed"
same "$(grep -oE '^(SUPER_ADMIN|OPERATOR|TEACHER|HOMEROOM_TEACHER|STUDENT)$' "$work/out" | sort | tr '\n' ' ')" \
  "HOMEROOM_TEACHER OPERATOR STUDENT SUPER_ADMIN TEACHER " "roles"
same "$(query identity <<<"SELECT count(*), count(DISTINCT password_hash) FROM users WHERE password_hash ~ '^.2'")" "5|1" "passwords"
hashes="SELECT string_agg(password_hash, ' ' ORDER BY id) FROM users"
same "$(query identity_rust <<<"$hashes")" "$(query identity <<<"$hashes")" "passwords on both sides"
python3 - "$REHEARSAL_DIR/accounts.json" "http://127.0.0.1:$REHEARSAL_DOOR_PORT/old/identity/3000" <<'END' || fail "an account cannot log in"
import json
import sys
import urllib.request
for account in json.load(open(sys.argv[1])).values():
    body = json.dumps({"identifier": account["login"], "password": account["password"]})
    request = urllib.request.Request(sys.argv[2] + "/sso/login", body.encode(), {
        "Content-Type": "application/json", "Origin": "https://" + sys.argv[2].split("/")[2]})
    assert urllib.request.urlopen(request).status == 204
END

passes measure
grep -qE '^new-identity +[0-9]+ +[0-9]+ +64$' "$work/out" || fail "no memory of new-identity: $(cat "$work/out")"
grep -q '^50 logins: 50 with status 204' "$work/out" || fail "logins: $(cat "$work/out")"

passes browser
grep -q -- '--host-resolver-rules=' "$work/out" || fail "no Chrome command"
same "$(curl -sk --resolve "hr.school.example:$REHEARSAL_SITE_PORT:127.0.0.1" "https://hr.school.example:$REHEARSAL_SITE_PORT/a?b=1")" \
  "hr.school.example/a?b=1" "site"

refuses "nothing was removed" down <<<"no"
[[ -d $REHEARSAL_DIR ]] || fail "the folder was removed without its name"
passes down <<<"$(basename "$REHEARSAL_DIR")"
[[ ! -e $REHEARSAL_DIR ]] || fail "the folder is still there"
same "$(mine)" "" "containers after down"
same "$(docker volume ls -q --filter label=com.docker.compose.project=rehearsal)" "" "volumes after down"
same "$(comm -23 <(echo "$others") <(docker ps -q | sort))" "" "containers of others that stopped"
echo "rehearse_test: passed"
