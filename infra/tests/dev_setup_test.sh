#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

code="$tmp/241-apps-dev"
etc="$tmp/etc-dev"
postgres=postgres:16-alpine

setup() {
  PATH="$tmp/bin:$PATH" SYSTEMD_DIR="$tmp" SYSTEMCTL_BIN=true DEV_PSQL="docker exec -i $id-postgres psql -U postgres" \
    bash "$code/infra/host/dev-setup.sh" "$@" >"$tmp/out" 2>&1
}

refused() {
  local message="$1"
  shift
  if setup "$@"; then fail "accepted: $*"; fi
  grep -q "$message" "$tmp/out" || fail "no '$message': $(<"$tmp/out")"
}

sql() {
  docker exec -i "$id-postgres" psql -U "$1" -h 127.0.0.1 -XqAt -v ON_ERROR_STOP=1 -d "$2" -c "$3" 2>&1
}

value() {
  sed -n "s/^$2=//p" "$etc/services/$1-service.env"
}

mkdir -p "$tmp/bin" "$etc" "$code/services"
cat >"$tmp/bin/docker" <<'SHIM'
#!/usr/bin/env bash
[[ "$1" == network ]] || exec "$DOCKER" "$@"
echo "$*" >>"$STATE"
[[ "$2" != inspect ]]
SHIM
chmod +x "$tmp/bin/docker"
DOCKER="$(command -v docker)"
export DOCKER STATE="$tmp/networks"
git ls-files -z --cached --others --exclude-standard infra services/identity-service/catalog 'services/*/.env.example' | xargs -0 cp --parents -t "$code"
sed -i "s|=/etc/241-apps-dev|=$etc|" "$code/infra/dev-site.conf"
started+=("$id-postgres")
docker run -d --name "$id-postgres" -e POSTGRES_HOST_AUTH_METHOD=scram-sha-256 -e POSTGRES_PASSWORD=made-up "$postgres" >/dev/null
wait_for docker exec "$id-postgres" pg_isready -h 127.0.0.1 -U postgres || fail "PostgreSQL did not start"
docker exec "$id-postgres" psql -U postgres -Xqc 'CREATE DATABASE employee' -c '\c employee' -c "CREATE TABLE employees AS SELECT 1 AS id"

if bash infra/host/dev-setup.sh db:5432 >"$tmp/out" 2>&1; then fail "it ran outside the folder of the dev site"; fi
refused "usage"
refused "storage.env" db:5432
printf 'S3_ENDPOINT=http://storage:9000\nS3_PUBLIC_ENDPOINT=https://files.example.test\nS3_BUCKET=school\nS3_ACCESS_KEY_ID=made-up\nS3_SECRET_ACCESS_KEY=made-up\n' >"$etc/storage.env"
refused "ending -dev" db:5432
sed -i 's/=school/=school-dev/' "$etc/storage.env"

setup db:5432 || fail "the setup failed: $(<"$tmp/out")"
expect "networks" "$(sed -n 's/network create //p' "$STATE" | paste -sd' ')" "241-apps-dev 241-apps-dev-rdm"
cmp -s infra/host/mts241dev.slice "$tmp/mts241dev.slice" || fail "the memory limit is not installed"
live="$(sed -nE 's/^  ([a-z]+)-service:$/\1/p' infra/compose/compose.yaml | sort)"
for service in $live; do
  [[ "$(value "$service" DATABASE_URL)" == postgresql://mts241_dev:*@db:5432/"${service}_dev" ]] || fail "$service has another database"
done
expect "owners" "$(sql postgres postgres "SELECT count(*) FROM pg_database WHERE pg_get_userbyid(datdba) = 'mts241_dev'" </dev/null)" "$(wc -l <<<"$live")"
password="$(value employee DATABASE_URL | sed -E 's|.*:([0-9a-f]{48})@.*|\1|')"
if grep -q "$password" "$tmp/out"; then fail "the password is in the output"; fi
expect "bucket" "$(grep -h '^S3_BUCKET=' "$etc"/services/*.env | sort -u)" S3_BUCKET=school-dev
[[ -z "$(value identity RESEND_API_KEY)$(value identity GOOGLE_CLIENT_ID)$(value assessment RDM_BASE_URL)" ]] || fail "mail, Google or RDM is on"

dev_sql() {
  docker exec -e "PGPASSWORD=$password" "$id-postgres" psql -U mts241_dev -h 127.0.0.1 -XqAt -d "$1" -c "$2" 2>&1
}
expect "own database" "$(dev_sql employee_dev 'CREATE EXTENSION pg_trgm; CREATE TABLE x (); SELECT 1')" 1
if dev_sql employee 'SELECT * FROM employees' >"$tmp/out"; then fail "the dev user reads a production table"; fi
grep -q "permission denied" "$tmp/out" || fail "another refusal: $(<"$tmp/out")"

before="$(cat "$etc"/services/*.env)"
setup db:5432 || fail "the second run failed: $(<"$tmp/out")"
expect "second run" "$(cat "$etc"/services/*.env)" "$before"
expect "table after the second run" "$(dev_sql employee_dev 'SELECT count(*) FROM x')" 0

echo PASS
