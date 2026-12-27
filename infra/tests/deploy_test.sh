#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.test GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.test
export STATE="$tmp/state" IMAGE_PREFIX=registry.test/school
code="$tmp/code"
real_path="$PATH"
DOCKER="$(command -v docker)"
export DOCKER

commit() {
  git -C "$code" add .
  git -C "$code" commit -q -m "$1"
  git -C "$code" rev-parse HEAD
}

deploy() {
  : >"$STATE/calls"
  env "$@" PATH="$tmp/bin:$real_path" bash "$code/infra/scripts/deploy.sh" >"$tmp/out" 2>&1
}

passes() {
  deploy "$@" || fail "the deploy failed: $(<"$tmp/out")"
}

fails() {
  local message="$1"
  shift
  if deploy "$@"; then fail "the deploy passed with $*"; fi
  grep -q "$message" "$tmp/out" || fail "no '$message' with $*: $(<"$tmp/out")"
}

ref() {
  git -C "$code" rev-parse --verify --quiet "refs/deploy/$1" || echo none
}

tags() {
  bash "$code/infra/scripts/image-tags.sh" | sed "s|.*=|$IMAGE_PREFIX/any:|"
}

steps() {
  sed -nE 's/^compose .*(pull|--migrate|up|ps -a)( .*)?$/\1/p; s/^curl .*/curl/p; s/^image rm.*/remove/p' "$STATE/calls" | uniq | paste -sd' '
}

migrated() {
  sed -n 's/^compose .* run --rm --no-deps \([a-z]*\)-service --migrate .*/\1/p' "$STATE/calls" | paste -sd' '
}

checked() {
  sed -n 's|^curl .*/health/||p' "$STATE/calls" | sort | paste -sd' '
}

services="$(sed -nE 's/^  ([a-z]+)-service:$/\1/p' infra/compose/compose.yaml)"
only_dev="counseling|library"

mkdir -p "$tmp/bin" "$STATE" "$code"/{crates,services/identity-service,apps/exam-web,packages/vite-config,infra/scripts,infra/compose,infra/gateway}
cat >"$tmp/bin/docker" <<'STUB'
#!/usr/bin/env bash
if [[ "$1" == compose ]]; then
  echo "$* [${IDENTITY_SERVICE_TAG:-}] <${COMPOSE_PROJECT_NAME:-}>" >>"$STATE/calls"
else
  echo "$*" >>"$STATE/calls"
fi
if [[ -n "${BROKEN_SETTINGS:-}" && "$1" == compose && "$*" != *" pull "* ]]; then
  echo "unterminated quoted value 'made-up-secret" >&2
  exit 1
fi
if [[ "$*" == "compose "*" config --services" ]]; then
  for tag in $(grep -oE '[A-Z_]+_TAG' infra/compose/compose.yaml); do export "$tag=x"; done
  exec "$DOCKER" "$@"
fi
if [[ -n "${FAIL_ON:-}" && "$*" == *"$FAIL_ON"* ]]; then exit 1; fi
case "$1 ${2:-}" in
  "info "*) echo / ;;
  "ps "*) if [[ -n "${HOLDER:-}" ]]; then printf 'holder\t127.0.0.1:%s->8080/tcp\n' "${GATEWAY_PORT:-8082}"; fi ;;
  "inspect "*) echo "$HOLDER" ;;
  "image ls") cat "$STATE/images" ;;
  "image rm")
    grep -vxF "$3" "$STATE/images" >"$STATE/left" || true
    mv "$STATE/left" "$STATE/images"
    ;;
esac
STUB
cat >"$tmp/bin/curl" <<'STUB'
#!/usr/bin/env bash
echo "curl $*" >>"$STATE/calls"
[[ -z "${FAIL_HEALTH:-}" || "$*" != *"$FAIL_HEALTH"* ]]
STUB
cat >"$tmp/bin/df" <<'STUB'
#!/usr/bin/env bash
printf 'Avail\n%s\n' "${FREE_KB:-99999999}"
STUB
cat >"$tmp/bin/ss" <<'STUB'
#!/usr/bin/env bash
echo "${LISTENS:-}"
STUB
chmod +x "$tmp/bin"/*

cp infra/scripts/{deploy,image-tags}.sh "$code/infra/scripts/"
cp infra/environment.sh infra/dev-site.conf "$code/infra/"
cp infra/compose/compose.yaml "$code/infra/compose/"
cp infra/gateway/health-checks.txt "$code/infra/gateway/"
for file in Cargo.toml Cargo.lock rust-toolchain.toml crates/x services/Dockerfile services/identity-service/x .dockerignore \
  package.json bun.lock bunfig.toml packages/vite-config/x apps/exam-web/x apps/Dockerfile apps/nginx.conf infra/hosts.json; do
  echo one >"$code/$file"
done
git init -q -b main "$code"
first="$(commit first)"
tags >"$tmp/first"
: >"$STATE/images"

fails "less than 5 GB" FREE_KB=5000000
expect "calls with a full disk" "$(steps)" ""
fails "holder, which is not part of 241-apps-platform" HOLDER=241-apps
expect "calls with a foreign container" "$(steps)" ""
fails "8082 is used by another program" LISTENS="LISTEN 0 511 127.0.0.1:8082"
fails "settings files cannot be read" BROKEN_SETTINGS=1
expect "calls with broken settings" "$(steps)" ""
if grep -q made-up "$tmp/out"; then fail "a value of a settings file is in the log"; fi
passes HOLDER=241-apps-platform LISTENS="LISTEN 0 511 127.0.0.1:8082"

passes
expect "order" "$(steps)" "pull --migrate up curl"
expect "pull" "$(grep -c -- 'pull --policy missing' "$STATE/calls")" 1
expect "migrations" "$(migrated)" "$(grep -vxE "$only_dev" <<<"$services" | paste -sd' ')"
expect "first migration" "$(migrated | cut -d' ' -f1)" identity
grep -q -- 'up -d --wait --wait-timeout 300 --remove-orphans' "$STATE/calls" || fail "up has other options"
expect "health checks" "$(checked)" "$(grep -vxE "$only_dev" <<<"$services" | sort | paste -sd' ')"
while read -r host path; do
  [[ "$host" != dev-* ]] || continue
  grep -q "^curl .*Host: $host http://127.0.0.1:8082$path\$" "$STATE/calls" || fail "$host$path was not checked"
done <infra/gateway/health-checks.txt
grep '^compose' "$STATE/calls" | grep -qvF "[$(bash "$code/infra/scripts/image-tags.sh" | sed -n 's/IDENTITY_SERVICE_TAG=//p')]" && fail "a call without the tags of the commit"
expect "current" "$(ref current)" "$first"
expect "previous" "$(ref previous)" none

for file in services/identity-service/x apps/exam-web/x infra/gateway/x; do echo two >"$code/$file"; done
second="$(commit second)"
tags >"$tmp/second"
fails "failed: pull" FAIL_ON="pull"
expect "after a failing pull" "$(steps)" "pull ps -a"
fails "failed: migrate employee" FAIL_ON="employee-service --migrate"
expect "after a failing migration" "$(steps)" "pull --migrate ps -a"
fails "failed: start" FAIL_ON="up -d"
expect "after a failing start" "$(steps)" "pull --migrate up ps -a"
fails "failed: health" FAIL_HEALTH=/health/student
expect "after a failing health check" "$(steps)" "pull --migrate up curl ps -a"
grep -q "docker logs" "$tmp/out" || fail "no hint to read the logs"
expect "current after failures" "$(ref current)" "$first"
passes
expect "current" "$(ref current)" "$second"
expect "previous" "$(ref previous)" "$first"
passes
expect "previous after the same deploy again" "$(ref previous)" "$first"

for file in services/identity-service/x apps/exam-web/x infra/gateway/x; do echo three >"$code/$file"; done
sed -i 's/Cargo.lock rust-toolchain.toml/Cargo.lock/' "$code/infra/scripts/image-tags.sh"
commit third >/dev/null
tags >"$tmp/third"
sort -u "$tmp/first" "$tmp/second" "$tmp/third" >"$STATE/images"
{
  echo "$IMAGE_PREFIX/exam-web:<none>"
  echo "$IMAGE_PREFIX/exam-web:latest"
  echo "elsewhere.test/exam-web:0123456789abcdef"
} | tee "$tmp/others" >>"$STATE/images"
before="$(<"$STATE/images")"
passes FAIL_ON="image rm"
expect "images after a failing removal" "$(<"$STATE/images")" "$before"
passes
expect "previous" "$(ref previous)" "$second"
expect "images that stay" "$(sort "$STATE/images")" "$(sort -u "$tmp/second" "$tmp/third" "$tmp/others")"

sed -i "s|=/etc/241-apps-dev|=$tmp/etc-dev|" "$code/infra/dev-site.conf"
commit "settings folder of the test" >/dev/null
git clone -q "$code" "$tmp/241-apps-dev"
code="$tmp/241-apps-dev"
mkdir -p "$tmp/etc-dev/services"
settings() {
  printf 'DATABASE_URL=postgresql://user:made-up@db:5432/%s\nS3_BUCKET=%s\n' "$1" "$2" >"$tmp/etc-dev/services/employee-service.env"
}
settings academic_dev files-dev
cp "$tmp/etc-dev/services/employee-service.env" "$tmp/etc-dev/services/academic-service.env"
settings employee files-dev
fails "1 settings files have a DATABASE_URL that does not end with _dev"
expect "calls with a production database" "$(steps)" ""
if grep -q made-up "$tmp/out"; then fail "a value of a settings file is in the log"; fi
settings employee_dev files
fails "1 settings files have a S3_BUCKET that does not end with -dev"
settings employee_dev "'files-dev'"
fails "8083 is used by another program" LISTENS="LISTEN 0 511 127.0.0.1:8083"
fails "holder, which is not part of 241-apps-dev" HOLDER=241-apps-platform
cp "$STATE/images" "$tmp/before"
passes HOLDER=241-apps-dev
expect "order of a dev deploy" "$(steps)" "pull --migrate up curl"
expect "migrations of a dev deploy" "$(migrated)" "$(paste -sd' ' <<<"$services")"
expect "health checks of a dev deploy" "$(checked)" "$(sort <<<"$services" | paste -sd' ')"
expect "projects of a dev deploy" "$(sed -n 's/^compose .*<\(.*\)>$/\1/p' "$STATE/calls" | sort -u)" 241-apps-dev
expect "ports of a dev deploy" "$(sed -n 's|^curl .*http://127.0.0.1:\([0-9]*\)/.*|\1|p' "$STATE/calls" | sort -u)" 8083
expect "images of production after a dev deploy" "$(<"$STATE/images")" "$(<"$tmp/before")"

echo PASS
