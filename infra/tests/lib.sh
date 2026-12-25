#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"
id="infra-test-$$"
tmp="$(mktemp -d)"
chmod 755 "$tmp"
nginx_image="$(sed -n 's/^FROM //p' infra/gateway/Dockerfile)"
started=()

cleanup() {
  if [[ -f "$tmp/override.yaml" ]]; then
    compose down --timeout 1 >/dev/null 2>&1 || true
  fi
  if [[ ${#started[@]} -gt 0 ]]; then
    docker rm -f "${started[@]}" >/dev/null 2>&1 || true
  fi
  docker network rm "$id" >/dev/null 2>&1 || true
  docker image rm "$id/gateway:test" >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

expect() {
  [[ "$2" == "$3" ]] || fail "$1: expected '$3', got '$2'"
}

wait_for() {
  for _ in $(seq 60); do
    "$@" >/dev/null 2>&1 && return 0
    sleep 0.25
  done
  return 1
}

json() {
  python3 -c 'import json, sys; print(json.load(sys.stdin)[sys.argv[1]])' "$1"
}

host_of() {
  python3 -c 'import json, sys; print(json.load(open("infra/hosts.json"))["apps"][sys.argv[1]]["host"])' "$1"
}

compose() {
  docker compose --env-file "$tmp/tags" -p "$id" -f infra/compose/compose.yaml -f "$tmp/override.yaml" "$@"
}

start_upstreams() {
  local app aliases=() ports
  docker network create "$id" >/dev/null
  ports="$(sed -nE 's/^ +server [a-z]+-service:([0-9]+) resolve;/    listen \1;/p' infra/gateway/nginx.conf)"
  cat >"$tmp/echo.conf" <<CONF
client_max_body_size 20m;
server {
$ports
    location / {
        proxy_set_header Host \$host;
        proxy_set_header X-Port \$server_port;
        proxy_pass http://127.0.0.1:9999;
    }
}
server {
    listen 9999;
    default_type application/json;
    location / {
        return 200 '{"port":"\$http_x_port","uri":"\$request_uri","host":"\$host","forwardedFor":"\$http_x_forwarded_for","proto":"\$http_x_forwarded_proto","serviceKey":"\$http_x_provisioning_token","size":"\$http_content_length"}';
    }
    location = /auth/broken {
        return 503 '{"statusCode":503,"message":"from the service"}';
    }
}
CONF
  for app in $(sed -nE 's/^ +server ([a-z]+-service):.*/\1/p' infra/gateway/nginx.conf); do
    aliases+=(--network-alias "$app")
  done
  started+=("$id-echo")
  docker run -d --name "$id-echo" --network "$id" "${aliases[@]}" -v "$tmp/echo.conf:/etc/nginx/conf.d/default.conf:ro,z" "$nginx_image" >/dev/null
  for app in $(sed -nE 's/^ +server ([a-z]+-web):.*/\1/p' infra/gateway/nginx.conf); do
    mkdir -p "$tmp/$app/_app"
    echo "page of $app" >"$tmp/$app/index.html"
    echo "script of $app" >"$tmp/$app/_app/x.js"
    started+=("$id-$app")
    docker run -d --name "$id-$app" --network "$id" --network-alias "$app" -v "$root/apps/nginx.conf:/etc/nginx/conf.d/default.conf:ro,z" -v "$tmp/$app:/usr/share/nginx/html:ro,z" "$nginx_image" >/dev/null &
  done
  wait
}

start_gateway() {
  local name
  docker build -q -f infra/gateway/Dockerfile -t "$id/gateway:test" . >/dev/null
  mkdir "$tmp/settings"
  for name in $(grep -oE '^  [a-z]+-service' infra/compose/compose.yaml); do
    : >"$tmp/settings/$name.env"
  done
  grep -oE '[A-Z_]+_TAG' infra/compose/compose.yaml | sed 's/$/=test/' >"$tmp/tags"
  {
    echo "IMAGE_PREFIX=$id"
    echo "SETTINGS_DIR=$tmp/settings"
  } >>"$tmp/tags"
  cat >"$tmp/override.yaml" <<YAML
services:
  gateway:
    ports: !override ['127.0.0.1::8080']
networks:
  platform:
    name: $id
YAML
  compose up -d --wait gateway >"$tmp/up" 2>&1 || { cat "$tmp/up" >&2; fail "the gateway did not start"; }
  gateway="http://$(compose port gateway 8080)"
  export gateway
}
