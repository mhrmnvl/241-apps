#!/usr/bin/env bash
set -euo pipefail
umask 077

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
infra=${REHEARSAL_INFRA:-$here/..}
old_repo=${OLD_REPO:-$HOME/projects/241-apps}
old_ref=${OLD_REF:-deploy-2026-12-16-5511faf}
read -ra databases <<<"${REHEARSAL_DATABASES:-identity academic student hr presence inventory portal admission assessment exam finance correspondence}"
read -ra old_services <<<"${REHEARSAL_OLD_SERVICES:-${databases[*]}}"
export REHEARSAL_DIR=${REHEARSAL_DIR:-$HOME/241-rehearsal}
export REHEARSAL_PG_PORT=${REHEARSAL_PG_PORT:-5440} REHEARSAL_DOOR_PORT=${REHEARSAL_DOOR_PORT:-8090}
export REHEARSAL_SITE_PORT=${REHEARSAL_SITE_PORT:-8443}
export IMAGE_PREFIX=${IMAGE_PREFIX:-ghcr.io/mhrmnvl/241-apps}
folder=$REHEARSAL_DIR
pg="docker exec -i -e PGUSER=mts241 rehearsal-postgres"

die() {
  echo "$*" >&2
  exit 1
}

sql() {
  docker exec -i rehearsal-postgres psql -U mts241 -X -q -A -t -F '|' -v ON_ERROR_STOP=1 -v VERBOSITY=terse -d "$1"
}

data() {
  docker compose -f "$here/rehearsal/compose.data.yaml" "$@"
}

random() {
  python3 -c 'import secrets; print(secrets.token_hex(32))'
}

prepare() {
  local parent=$folder disk
  while [[ ! -d $parent ]]; do parent=$(dirname "$parent"); done
  ! git -C "$parent" rev-parse --is-inside-work-tree >/dev/null 2>&1 || die "$folder is inside a Git repository. Choose another REHEARSAL_DIR."
  [[ ! -d $folder || -e $folder/password || -z $(ls -A "$folder") ]] || die "$folder holds other files. Choose another REHEARSAL_DIR."
  disk=$(df --output=avail -BG "$(docker info -f '{{.DockerRootDir}}')" | tr -dc '0-9\n' | tail -1)
  ((disk >= 15)) || die "Only $disk GB is free on the disk of Docker, 15 are needed."
  install -d -m 700 "$folder"
  [[ -s $folder/password ]] || random >"$folder/password"
  REHEARSAL_PG_PASSWORD=$(<"$folder/password")
  export REHEARSAL_PG_PASSWORD
}

old_files() {
  [[ ! -e $folder/old/infra ]] || return 0
  mkdir -p "$folder/old"
  git -C "$old_repo" archive "$old_ref" infra services contracts | tar -x -C "$folder/old"
}

data_up() {
  prepare
  old_files
  mkdir -p "$folder/door/conf.d" "$folder/door/site/nginx"
  cat >"$folder/door/conf.d/default.conf" <<'END'
map $request_uri $target {
    default "";
    "~^/(?<side>old|new)/(?<service>[a-z]+)/(?<port>[0-9]+)(?<rest>/.*)$" $side-$service:$port$rest;
}
server {
    listen 8090;
    resolver 127.0.0.11 valid=5s;
    client_max_body_size 20m;
    proxy_read_timeout 90s;
    location / {
        if ($target = "") { return 404; }
        proxy_set_header Host $http_host;
        proxy_pass http://$target;
    }
}
END
  chmod -R a+rX "$folder/door"
  data up -d --wait >/dev/null
}

fresh() {
  sql postgres <<<"DROP DATABASE IF EXISTS \"$1\" WITH (FORCE)"
  sql postgres <<<"CREATE DATABASE \"$1\" TEMPLATE template0"
}

each() {
  local db failed=0
  for db in "${databases[@]}"; do
    while (($(jobs -rp | wc -l) >= 3)); do wait -n || failed=1; done
    "$@" "$db" &
  done
  while (($(jobs -p | wc -l) > 0)); do wait -n || failed=1; done
  return "$failed"
}

fill() {
  local db=$1
  fresh "$db"
  fresh "${db}_model"
  python3 "$here/samples.py" "$db" --old "$folder/old/services" --new "$here/../../services" --pg "$pg"
  sql postgres <<<"DROP DATABASE \"${db}_model\""
  echo "$db: made-up rows"
}

run_samples() {
  data_up
  each fill
}

decrypt() {
  local db=$3 errors
  fresh "$db"
  errors=$(age -d -i "$2" "$1/$db.dump.age" |
    docker exec -i rehearsal-postgres pg_restore -U mts241 -d "$db" --no-owner --no-privileges --exit-on-error 2>&1 >/dev/null) || {
    echo "$db: not restored" >&2
    PYTHONPATH=$here python3 -c 'import sys; from copy_db import safe; print(safe(sys.stdin.read()))' <<<"$errors" >&2
    return 1
  }
  echo "$db: restored"
}

run_restore() {
  local backup=${1:?usage: rehearse.sh restore <backup folder> <age key file>} key=${2:?the age key file is missing} db
  for db in "${databases[@]}"; do
    [[ -s $backup/$db.dump.age ]] || die "$backup has no $db.dump.age"
  done
  (cd "$backup" && sha256sum --quiet -c SHA256SUMS >&2) || die "The backup does not match SHA256SUMS. Nothing was restored."
  data_up
  each decrypt "$backup" "$key"
}

old_settings() {
  local service ports
  [[ ! -e $folder/old-env ]] || return 0
  rm -rf "$folder/old-env.partial"
  mkdir "$folder/old-env.partial"
  ports=$(python3 -c 'import json, sys
print(json.dumps({n: s["upstream"].split(":")[1] for n, s in json.load(open(sys.argv[1]))["services"].items()}))' \
    "$folder/old/infra/deployment/lock.json")
  PROV_DB_USER=mts241 PROV_DB_PASSWORD=$REHEARSAL_PG_PASSWORD PROV_DB_HOST=rehearsal-postgres
  PROV_JWT_SECRET=$(random) PROV_TOKEN=$(random) PROV_ADMIN_PASSWORD=$(random) PROV_EXAM_ACCESS_SECRET=$(random)
  PROV_S3_KEY=rehearsal PROV_S3_SECRET=rehearsal PROV_S3_ENDPOINT=http://rehearsal-files:8333 PROV_BUCKET=241-apps
  PROV_GOOGLE_ID=rehearsal PROV_GOOGLE_SECRET=rehearsal PROV_LOCK=$folder/old/infra/deployment/lock.json
  export PROV_DB_USER PROV_DB_PASSWORD PROV_DB_HOST PROV_JWT_SECRET PROV_TOKEN PROV_ADMIN_PASSWORD PROV_EXAM_ACCESS_SECRET \
    PROV_S3_KEY PROV_S3_SECRET PROV_S3_ENDPOINT PROV_BUCKET PROV_GOOGLE_ID PROV_GOOGLE_SECRET PROV_LOCK
  for service in $(python3 -c 'import json, sys; print(*json.loads(sys.argv[1]))' "$ports"); do
    python3 "$folder/old/infra/scripts/provision-env.py" "$folder/old/services/$service-service/.env.example" \
      "$folder/old-env.partial/$service-service.env" "$service" "$ports"
    sed -i -E "s#(@rehearsal-postgres:)5432/#\1$REHEARSAL_PG_PORT/#" "$folder/old-env.partial/$service-service.env"
  done
  mv "$folder/old-env.partial" "$folder/old-env"
}

run_up-old() {
  data_up
  old_settings
  rm -rf "$folder/old/infra/compose/env"
  cp -r "$folder/old-env" "$folder/old/infra/compose/env"
  docker compose -f "$folder/old/infra/compose/compose.yaml" config --format json "${old_services[@]/%/-service}" |
    python3 "$here/rehearsal/isolate.py" old '' "${old_services[@]/%/-service}" >"$folder/old.json"
  docker compose -f "$folder/old.json" up -d --wait --wait-timeout 900
}

run_up-new() {
  local db tags name image url failed=0
  for name in compose/compose.yaml scripts/image-tags.sh scripts/write-env.py; do
    [[ -e $infra/$name ]] || die "$name is not in infra yet (package J1)."
  done
  data_up
  old_settings
  tags=$(bash "$infra/scripts/image-tags.sh")
  set -a
  eval "$tags"
  set +a
  export SETTINGS_DIR=$folder/new-env
  python3 "$infra/scripts/write-env.py" --old "$folder/old-env" --new "$SETTINGS_DIR" --without RDM_BASE_URL,RDM_CREDENTIAL_KEY,RESEND_API_KEY,RESEND_FROM_EMAIL
  docker compose -f "$infra/compose/compose.yaml" config --format json |
    python3 "$here/rehearsal/isolate.py" new _rust >"$folder/new.json"
  docker compose -f "$folder/new.json" down >/dev/null 2>&1
  mkdir -p "$folder/reports"
  url="postgres://mts241:$REHEARSAL_PG_PASSWORD@rehearsal-postgres:$REHEARSAL_PG_PORT/other?sslmode=disable"
  for db in "${databases[@]}"; do
    image=$(python3 -c 'import json, sys
print(json.load(open(sys.argv[1]))["services"].get(sys.argv[2] + "-service", {}).get("image", ""))' "$folder/new.json" "$db")
    name=${REHEARSAL_MIGRATE:-docker run --rm --network rehearsal-new -e DATABASE_URL $image --migrate}
    sql postgres <<<"DROP DATABASE IF EXISTS \"${db}_rust\" WITH (FORCE)"
    MIGRATE_URL=$url python3 "$here/copy_db.py" --database "$db" --source "$db" --target "${db}_rust" --pg "$pg" \
      --migrate "${name//\{db\}/$db}" --report "$folder/reports/$db.json" || failed=1
  done
  python3 "$here/show_reports.py" "$folder/reports" "${databases[@]}"
  ((failed == 0)) || die "The copy found problems. The new system was not started."
  docker compose -f "$folder/new.json" up -d --wait --wait-timeout 300
}

run_accounts() {
  data_up
  python3 "$here/rehearsal/accounts.py" "$pg" "$folder/accounts.json"
}

memory() {
  docker stats --no-stream --format '{{.Name}} {{.MemUsage}}' "$@" | python3 -c '
import re, sys
for line in sys.stdin:
    name, size, unit = re.match(r"(\S+) ([0-9.]+)([KMG]?i?B)", line).groups()
    print(name, round(float(size) * {"B": 1 / 1048576, "KiB": 1 / 1024, "MiB": 1, "GiB": 1024}[unit] + 0.5))'
}

run_measure() {
  local names logins
  [[ -s $folder/accounts.json ]] || die "Run accounts first."
  mapfile -t names < <(docker ps --filter label=com.docker.compose.project=rehearsal-new --format '{{.Names}}' | sort)
  ((${#names[@]} > 0)) || die "Run up-new first."
  python3 -c 'import json, sys
account = list(json.load(open(sys.argv[1])).values())[0]
json.dump({"login": account["login"], "password": account["password"]}, sys.stdout)' \
    "$folder/accounts.json" >"$folder/login.json"
  memory "${names[@]}" >"$folder/rest"
  : >"$folder/peak"
  seq 50 | xargs -P 50 -I{} curl -s -m 60 -o /dev/null -w '%{http_code}\n' -H 'Content-Type: application/json' \
    -H "Origin: https://127.0.0.1:$REHEARSAL_DOOR_PORT" --data "@$folder/login.json" \
    "http://127.0.0.1:$REHEARSAL_DOOR_PORT/new/identity/3000/sso/login" >"$folder/logins" &
  logins=$!
  while kill -0 "$logins" 2>/dev/null; do memory "${names[@]}" >>"$folder/peak"; done
  wait "$logins" || true
  memory "${names[@]}" >>"$folder/peak"
  rm "$folder/login.json"
  echo "50 logins: $(sort "$folder/logins" | uniq -c | awk '{printf "%s%s with status %s", (NR > 1 ? ", " : ""), $1, $2}')"
  printf '%-26s %8s %8s %8s\n' container 'rest MB' 'peak MB' 'limit MB'
  awk 'NR == FNR {rest[$1] = $2; peak[$1] = $2; next} $2 > peak[$1] {peak[$1] = $2}
    END {for (name in rest) printf "%-26s %8d %8d %8d\n", name, rest[name], peak[name], (peak[name] < 32 ? 64 : peak[name] * 2)}' \
    "$folder/rest" "$folder/peak" | sort
}

run_browser() {
  local domain names
  [[ -e $infra/host/site.conf.in && -e $infra/hosts.json ]] || die "host/site.conf.in is not in infra yet (package J1)."
  data_up
  read -r domain names < <(python3 -c 'import json, sys
hosts = json.load(open(sys.argv[1]))
print(hosts["domain"], *sorted({n for app in hosts["apps"].values() if "host" in app for n in [app["host"], *app.get("redirects", [])]}))' "$infra/hosts.json")
  [[ -s $folder/door/site/key.pem ]] || openssl req -x509 -newkey rsa:2048 -nodes -days 60 -subj "/CN=$domain" \
    -addext "subjectAltName=DNS:$domain,DNS:*.$domain" -keyout "$folder/door/site/key.pem" -out "$folder/door/site/cert.pem" 2>/dev/null
  : >"$folder/door/site/nginx/open.conf"
  cp "$infra/host/maintenance.html" "$folder/door/site/nginx/maintenance.html"
  {
    sed -e "s#@SERVER_NAMES@#$names#; s#@DOMAIN@#$domain#; s#@CLOUDFLARE_ONLY@#/etc/241-apps/nginx/open.conf#" \
      -e 's#@CERTIFICATE@#/etc/241-apps/cert.pem#; s#@CERTIFICATE_KEY@#/etc/241-apps/key.pem#' \
      -e 's#http://127.0.0.1:8082#http://new-gateway:8080#' "$infra/host/site.conf.in"
    cat <<END
server {
    listen 443 ssl;
    server_name storage.$domain;
    ssl_certificate /etc/241-apps/cert.pem;
    ssl_certificate_key /etc/241-apps/key.pem;
    client_max_body_size 20m;
    location / {
        proxy_set_header Host \$host;
        proxy_pass http://rehearsal-files:8333;
    }
}
END
  } >"$folder/door/conf.d/site.conf"
  chmod -R a+rX "$folder/door"
  docker exec rehearsal-door nginx -s reload 2>/dev/null
  echo "google-chrome --user-data-dir=$folder/chrome --ignore-certificate-errors --no-first-run" \
    "--host-resolver-rules='MAP $domain 127.0.0.1:$REHEARSAL_SITE_PORT, MAP *.$domain 127.0.0.1:$REHEARSAL_SITE_PORT, MAP * ~NOTFOUND'" \
    "https://$domain"
}

run_down() {
  local name file answer=
  [[ -d $folder ]] || die "$folder does not exist."
  prepare
  for name in new old; do
    [[ ! -s $folder/$name.json ]] || docker compose -f "$folder/$name.json" down >/dev/null 2>&1
  done
  data down >/dev/null 2>&1
  echo "The containers are stopped."
  read -rp "Type '$(basename "$folder")' to remove $folder and the databases: " answer || true
  [[ $answer == "$(basename "$folder")" ]] || die "Not the name of the folder, nothing was removed."
  data down -v >/dev/null 2>&1
  for file in accounts.json password; do
    [[ ! -e $folder/$file ]] || shred -u "$folder/$file"
  done
  rm -rf -- "${folder:?}"
  echo "Removed."
}

command=${1:-}
case $command in
  restore | samples | up-old | up-new | accounts | browser | measure | down) ;;
  *) die "usage: rehearse.sh restore <backup folder> <age key file> | samples | up-old | up-new | accounts | browser | measure | down" ;;
esac
shift
"run_$command" "$@"
