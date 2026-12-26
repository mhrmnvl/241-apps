#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

status() {
  curl -s -o "$tmp/body" -D "$tmp/headers" -w '%{http_code}' "$@"
}

header() {
  tr -d '\r' <"$tmp/headers" | sed -n "s/^$1: //Ip" | paste -sd'|'
}

start_upstreams
start_gateway

while read -r app host; do
  expect "$host status" "$(status -H "Host: $host" "$gateway/")" 200
  expect "$host page" "$(<"$tmp/body")" "page of $app-web"
done < <(python3 -c 'import json
for name, app in json.load(open("infra/hosts.json"))["apps"].items():
    for host in (app.get("host"), app["dev"]):
        if host: print(name, host)')

main="$(host_of portal)"
for name in portal www; do
  expect "$name redirect" "$(status -H "Host: $name.$main" "$gateway/berita/1?a=b")" 301
  expect "$name target" "$(header location)" "https://$main/berita/1?a=b"
done
expect "unknown host" "$(status -H "Host: other.example.test" "$gateway/")" 404
expect "container check" "$(status "$gateway/gateway-health")" 200

inventory="$(host_of inventory)"
expect "reload of a page named like a foreign API" "$(status -H "Host: $inventory" -H 'Sec-Fetch-Mode: navigate' "$gateway/students/1")" 200
expect "page" "$(<"$tmp/body")" "page of inventory-web"
expect "fetch of a foreign API" "$(status -H "Host: $inventory" -H 'Sec-Fetch-Mode: cors' "$gateway/students/1")" 404
expect "type of the refusal" "$(header content-type)" application/json
expect "refusal" "$(json statusCode <"$tmp/body")" 404

academic="$(host_of academic)"
expect "service" "$(status -H "Host: $academic" -H 'Sec-Fetch-Mode: cors' -H 'X-Forwarded-For: 9.9.9.9, 1.2.3.4, 5.6.7.8' -H 'X-Provisioning-Token: leaked' "$gateway/students/1?page=2")" 200
expect "service port" "$(json port <"$tmp/body")" 3900
expect "path" "$(json uri <"$tmp/body")" "/students/1?page=2"
expect "host" "$(json host <"$tmp/body")" "$academic"
expect "service key from outside" "$(json serviceKey <"$tmp/body")" ""
expect "protocol" "$(json proto <"$tmp/body")" https
expect "address third from the end" "$(json forwardedFor <"$tmp/body" | awk -F', ' '{ print $(NF - 2) }')" 1.2.3.4
expect "health" "$(status -H "Host: $academic" "$gateway/health/student")" 200
expect "health path" "$(json uri <"$tmp/body")" /health

for pair in "/_app/x.js=public, max-age=31536000, immutable" "/index.html=no-cache" "/=no-cache" "/students=" "/_app/missing.js="; do
  path="${pair%%=*}"
  status -H "Host: $academic" -H 'Sec-Fetch-Mode: cors' "$gateway$path" >/dev/null
  [[ "$path" == / ]] && status -H "Host: $academic" "$gateway/" >/dev/null
  expect "$path cache" "$(header cache-control)" "${pair#*=}"
  expect "$path frame header" "$(header x-frame-options)" SAMEORIGIN
  expect "$path type header" "$(header x-content-type-options)" nosniff
  expect "$path policy" "$(header content-security-policy)" "script-src 'self'; frame-ancestors 'self'; object-src 'none'; base-uri 'self'"
done
expect "missing script" "$(status -H "Host: $academic" "$gateway/_app/missing.js")" 404

head -c 9000000 /dev/zero >"$tmp/nine"
head -c 12000000 /dev/zero >"$tmp/twelve"
expect "9 MB" "$(status -H "Host: $academic" --data-binary "@$tmp/nine" "$gateway/students/import")" 200
expect "size that arrives" "$(json size <"$tmp/body")" 9000000
expect "12 MB" "$(status -H "Host: $academic" --data-binary "@$tmp/twelve" "$gateway/students/import")" 413

status -H "Host: $academic" -H 'Accept-Encoding: gzip' "$gateway/students" >/dev/null
expect "JSON encoding" "$(header content-encoding)" gzip
expect "vary" "$(header vary)" Accept-Encoding

echo PASS
