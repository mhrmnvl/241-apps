#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
export NGINX_LOG_DIR="$tmp"
id="smoke-$$-$RANDOM"
emitter="$id-emitter"
compose=(docker compose -p logging-smoke -f compose.observability.yaml)

cleanup() {
  docker rm -f "$emitter" >/dev/null 2>&1 || true
  "${compose[@]}" down -v >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT

fail() {
  echo "FAIL: $1" >&2
  "${compose[@]}" logs --tail 40 >&2 || true
  exit 1
}

query() {
  curl -fsS http://127.0.0.1:9428/select/logsql/query --data-urlencode "query=$1" 2>/dev/null || true
}

expect() {
  local out
  for _ in $(seq 30); do
    out=$(query "$1")
    if grep -qF -- "$2" <<<"$out"; then
      return 0
    fi
    sleep 1
  done
  fail "query '$1' did not return '$2', got: $out"
}

chmod 755 "$tmp"
echo "203.0.113.9 - - nginx-line-$id" >"$tmp/access.log"

"${compose[@]}" up -d
docker run -d --name "$emitter" --label com.docker.compose.service=smoke-svc postgres:16-alpine sh -c \
  "sleep 3
   echo '{\"level\":\"ERROR\",\"message\":\"boom\",\"x-request-id\":\"$id\"}'
   echo '{\"timestamp\":\"2000-01-01T00:00:00Z\",\"level\":\"WARN\",\"fields\":{\"message\":\"nested-$id\",\"module\":\"billing\"},\"span\":{\"name\":\"request\",\"path\":\"/bills/{id}\",\"request_id\":\"span-$id\"}}'
   echo 'plain line $id'
   sleep 60" >/dev/null

expect "request_id:\"$id\"" '"service":"smoke-svc"'
expect "request_id:\"$id\"" '"_msg":"boom"'
expect "_msg:\"plain line $id\"" '"service":"smoke-svc"'
expect "_msg:\"nested-$id\" module:billing" '"level":"WARN"'
expect "request_id:\"span-$id\"" '"path":"/bills/{id}"'
expect "_msg:\"nginx-line-$id\"" '"service":"nginx"'

for address in $(hostname -I); do
  if curl -fsS -m 3 -o /dev/null "http://$([[ $address == *:* ]] && echo "[$address]" || echo "$address"):9428/health" 2>/dev/null; then
    fail "VictoriaLogs reachable on $address"
  fi
done

echo PASS
