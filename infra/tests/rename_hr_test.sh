#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

etc="$tmp/etc"
settings="$etc/services"

rename() {
  PATH="$tmp/bin:$PATH" SETTINGS_ROOT="$etc" RENAME_PSQL="$DOCKER exec -i $id-postgres psql -U postgres" \
    bash infra/host/rename-hr.sh >"$tmp/out" 2>&1
}

refused() {
  if rename; then fail "accepted: $1"; fi
  grep -q "$1.*nothing was changed" "$tmp/out" || fail "no '$1': $(<"$tmp/out")"
}

databases() {
  "$DOCKER" exec "$id-postgres" psql -U postgres -XqAt -c \
    "SELECT string_agg(datname, ' ' ORDER BY datname) FROM pg_database WHERE datname IN ('hr', 'employee')"
}

mkdir -p "$tmp/bin" "$settings" "$tmp/old"
DOCKER="$(command -v docker)"
export STATE="$tmp/docker"
cat >"$tmp/bin/docker" <<'SHIM'
#!/usr/bin/env bash
echo "$*" >>"$STATE"
[[ "$1" != ps ]] || echo running-one
SHIM
chmod +x "$tmp/bin/docker"
started+=("$id-postgres")
"$DOCKER" run -d --name "$id-postgres" -e POSTGRES_PASSWORD=made-up postgres:16-alpine >/dev/null
wait_for "$DOCKER" exec "$id-postgres" pg_isready -h 127.0.0.1 -U postgres || fail "PostgreSQL did not start"

refused "hr-service.env does not exist"
for service in $(sed -nE 's/^  ([a-z]+)-service:$/\1/p' infra/compose/compose.yaml); do
  sed -nE 's/^(# *)?(S3_[A-Z_]+|RDM_[A-Z_]+|GOOGLE_[A-Z_]+|RESEND_[A-Z_]+|EXAM_ACCESS_CODE_SECRET)=.*/\2=made-up/p' \
    "services/$service-service/.env.example" >"$tmp/old/$service-service.env"
  echo "DATABASE_URL=postgresql://mts241:made-up@db:5432/$service" >>"$tmp/old/$service-service.env"
done
infra/scripts/write-env.py --old "$tmp/old" --new "$settings" >/dev/null
wanted="$(cat "$settings"/*.env)"
mv "$settings/employee-service.env" "$settings/hr-service.env"
sed -i 's|/employee$|/hr|' "$settings/hr-service.env"
sed -i 's|^EMPLOYEE_SERVICE_URL=.*|HR_SERVICE_URL=http://hr-service:3800|; s|employee=https://employee\.|hr=https://hr.|' "$settings"/*.env
echo 'BACKUP_DATABASES="identity hr presence"' >"$etc/backup.env"
refused "the database hr must exist"
"$DOCKER" exec "$id-postgres" createdb -U postgres hr

rename || fail "the rename failed: $(<"$tmp/out")"
expect "databases" "$(databases)" employee
expect "settings" "$(cat "$settings"/*.env)" "$wanted"
expect "backup list" "$(<"$etc/backup.env")" 'BACKUP_DATABASES="identity employee presence"'
expect "kept settings" "$(grep -c '/hr$' "$etc/services-before-employee/hr-service.env")" 1
expect "stopped container" "$(tail -1 "$STATE")" "stop running-one"
refused "hr-service.env does not exist"

echo PASS
