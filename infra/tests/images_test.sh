#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
prefix="${IMAGE_PREFIX:-ghcr.io/mts241alikhlash/241-apps}"
id="images-test-$$"
tmp="$(mktemp -d)"

cleanup() {
  docker rm -f "$id" "$id-db" >/dev/null 2>&1 || true
  docker network rm "$id" >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT

fail() {
  echo "FAIL: $1" >&2
  docker logs --tail 20 "$id" >&2 2>/dev/null || true
  exit 1
}

wait_for() {
  for _ in $(seq 40); do
    "$@" >/dev/null 2>&1 && return 0
    sleep 0.5
  done
  return 1
}

config() {
  docker image inspect --format "$2" "$1"
}

check_service() {
  local name="$1" image="$2" database
  database="${name%-service}"
  [[ "$(config "$image" '{{.Config.User}}')" =~ ^(nonroot|65532) ]] || fail "$name runs as root"
  [[ "$(config "$image" '{{json .Config.Healthcheck.Test}}')" == *--healthcheck* ]] || fail "$name has no health check"
  config "$image" '{{json .Config.Env}}' | grep -q '"PORT=' && fail "$name sets PORT"
  local restricted=(--network "$id" --read-only --cap-drop ALL --security-opt no-new-privileges)
  local code=0
  docker run --rm "${restricted[@]}" "$image" --healthcheck >/dev/null 2>&1 || code=$?
  [[ "$code" == 1 ]] || fail "$name --healthcheck without a server gave exit code $code"

  docker run -d --name "$id-db" --network "$id" --tmpfs /var/lib/postgresql/data \
    -e POSTGRES_USER=mts241 -e POSTGRES_PASSWORD=made-up -e "POSTGRES_DB=$database" postgres:16-alpine >/dev/null
  wait_for docker exec "$id-db" pg_isready -h 127.0.0.1 -U mts241 -d "$database" || fail "the test database did not start"
  grep -vE '^(#|$|DATABASE_URL=|PROVISIONING_SERVICE_TOKEN=|JWT_SECRET=)' "services/$name/.env.example" >"$tmp/env"
  {
    echo "DATABASE_URL=postgresql://mts241:made-up@$id-db:5432/$database"
    echo "PROVISIONING_SERVICE_TOKEN=made-up-token-made-up-token-made-up"
    echo "JWT_SECRET=made-up-secret-made-up-secret-made-up-secret"
  } >>"$tmp/env"
  docker run --rm "${restricted[@]}" --env-file "$tmp/env" "$image" --migrate >"$tmp/out" 2>&1 || { cat "$tmp/out" >&2; fail "$name --migrate"; }
  docker run -d --name "$id" "${restricted[@]}" --env-file "$tmp/env" "$image" >/dev/null
  wait_for docker exec "$id" /usr/local/bin/service --healthcheck || fail "$name did not start"
  docker rm -f "$id" "$id-db" >/dev/null
}

check_app() {
  local name="$1" image="$2" address asset
  [[ "$(config "$image" '{{.Config.User}}')" == 101 ]] || fail "$name runs as root"
  docker run -d --name "$id" -p 127.0.0.1::8080 --read-only --tmpfs /tmp --cap-drop ALL --security-opt no-new-privileges "$image" >/dev/null
  address="http://$(docker port "$id" 8080 | head -1)"
  wait_for curl -fsS "$address/" || fail "$name did not start"
  curl -fsS -D "$tmp/index.headers" -o "$tmp/index" "$address/index.html"
  grep -qi '^cache-control: no-cache' "$tmp/index.headers" || fail "$name: /index.html may be cached"
  curl -fsS -o "$tmp/unknown" "$address/any/unknown/path"
  cmp -s "$tmp/index" "$tmp/unknown" || fail "$name: an unknown path does not give index.html"
  asset="$(grep -oE '/_app/[^"]+' "$tmp/index" | head -1)"
  [[ -n "$asset" ]] || fail "$name: index.html names no file below /_app/"
  curl -fsS -o /dev/null -D - "$address$asset" | grep -qi '^cache-control:.*immutable' || fail "$name: $asset is not immutable"
  [[ "$(curl -s -D "$tmp/missing" -o /dev/null -w '%{http_code}' "$address/_app/missing.js")" == 404 ]] || fail "$name: a missing file below /_app/ is not 404"
  if grep -qi immutable "$tmp/missing"; then fail "$name: browsers keep a missing file for a year"; fi
  docker rm -f "$id" >/dev/null
}

[[ $# -gt 0 ]] || { echo "usage: images_test.sh <image>..." >&2; exit 2; }
tags="$(infra/scripts/image-tags.sh)"
docker network create "$id" >/dev/null
for name in "$@"; do
  variable="${name//-/_}"
  image="$prefix/$name:$(sed -n "s/^${variable^^}_TAG=//p" <<<"$tags")"
  docker image inspect "$image" >/dev/null 2>&1 || fail "there is no image $image"
  case "$name" in
    *-service) check_service "$name" "$image" ;;
    *-web) check_app "$name" "$image" ;;
    *) fail "unknown image $name" ;;
  esac
  echo "PASS $name"
done
