#!/usr/bin/env bash
set -euo pipefail
umask 077

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
source infra/environment.sh "$PWD"
if [[ "${RELEASE_BRANCH:-main}" != dev ]]; then
  echo "run this in the folder 241-apps-dev" >&2
  exit 1
fi
if [[ ! "${1:-}" =~ ^[A-Za-z0-9.-]+:[0-9]+$ ]]; then
  echo "usage: dev-setup.sh <database host>:<port>" >&2
  exit 2
fi
storage="$SETTINGS_ROOT/storage.env"
if ! grep -qE '^S3_BUCKET=.+-dev$' "$storage"; then
  echo "$storage must have the S3_ values of a bucket with the ending -dev" >&2
  exit 1
fi

slice="$CGROUP_PARENT"
install -m 644 "infra/host/$slice" "${SYSTEMD_DIR:-/etc/systemd/system}/$slice"
"${SYSTEMCTL_BIN:-systemctl}" daemon-reload
for name in "${NETWORK:?}" "${RDM_NETWORK:?}"; do
  docker network inspect "$name" >/dev/null 2>&1 || docker network create "$name" >/dev/null
done

password="$(sed -n 's|^DATABASE_URL=postgresql://mts241_dev:\([0-9a-f]*\)@.*|\1|p' "$SETTINGS_DIR/identity-service.env" 2>/dev/null || true)"
password="${password:-$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')}"
read -ra psql <<<"${DEV_PSQL:-sudo -n -u postgres psql}"
mapfile -t services < <(sed -nE 's/^  ([a-z]+)-service:$/\1/p' infra/compose/compose.yaml)
"${psql[@]}" -X -q -v ON_ERROR_STOP=1 -d postgres <<SQL
SELECT 'CREATE ROLE mts241_dev' WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'mts241_dev') \gexec
ALTER ROLE mts241_dev LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE CONNECTION LIMIT 30 PASSWORD '$password';
SELECT format('CREATE DATABASE %I OWNER mts241_dev', name)
FROM unnest(string_to_array('${services[*]/%/_dev}', ' ')) name
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = name) \gexec
SQL

old="$(mktemp -d)"
trap 'rm -rf "$old"' EXIT
for service in "${services[@]}"; do
  {
    grep '^S3_' "$storage"
    echo "DATABASE_URL=postgresql://mts241_dev:$password@$1/${service}_dev"
    if [[ ! -e "$SETTINGS_DIR/exam-service.env" ]]; then
      echo "EXAM_ACCESS_CODE_SECRET=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')"
    fi
  } >"$old/$service-service.env"
done
infra/scripts/write-env.py --old "$old" --new "$SETTINGS_DIR" \
  --without RDM_BASE_URL,RDM_CREDENTIAL_KEY,RESEND_API_KEY,RESEND_FROM_EMAIL,GOOGLE_CLIENT_ID,GOOGLE_CLIENT_SECRET,GOOGLE_CALLBACK_URL,GOOGLE_OAUTH_SUCCESS_REDIRECT_URL
