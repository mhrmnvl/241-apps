#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
compose=(docker compose -p monitoring-smoke -f compose.monitoring.yaml)

keys=$(mktemp -d)
ssh-keygen -q -t ed25519 -N "" -f "$keys/hub"
BESZEL_AGENT_KEY=$(cat "$keys/hub.pub")
export BESZEL_AGENT_KEY

cleanup() {
  rm -rf "$keys"
  "${compose[@]}" down -v >/dev/null 2>&1 || true
}
trap cleanup EXIT

fail() {
  echo "FAIL: $1" >&2
  "${compose[@]}" logs --tail 40 >&2 || true
  exit 1
}

"${compose[@]}" config -q
"${compose[@]}" up -d

status=000
for _ in $(seq 30); do
  status=$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8090 || true)
  [[ $status == 200 ]] && break
  sleep 1
done
[[ $status == 200 ]] || fail "hub returned $status"

running=$("${compose[@]}" ps --status running --services)
grep -qx beszel-agent <<<"$running" || fail "agent is not running"

for address in $(hostname -I); do
  if curl -s -m 3 -o /dev/null "http://$([[ $address == *:* ]] && echo "[$address]" || echo "$address"):8090"; then
    fail "hub reachable on $address"
  fi
done

echo PASS
