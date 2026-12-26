#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

host_image=nginx:1.24-alpine@sha256:77e5d4a6ad906c5d3793764085706577fa705b1dc6f244ea0241c4b5e2155385
domain="$(host_of portal)"
exam="$(host_of exam)"
academic="$(host_of academic)"

ask() {
  local host="$1" path="$2"
  shift 2
  curl -sk -o "$tmp/body" -D "$tmp/headers" -w '%{http_code}' --resolve "$host:$port:127.0.0.1" "https://$host:$port$path" "$@"
}

header() {
  tr -d '\r' <"$tmp/headers" | sed -n "s/^$1: //Ip" | paste -sd'|'
}

install_site() {
  NGINX_DIR="$tmp/nginx" SETTINGS_ROOT="$tmp/241-apps" NGINX_BACKUP_DIR="$tmp/backup" \
    NGINX_BIN="$tmp/bin/nginx" SYSTEMCTL_BIN="$tmp/bin/systemctl" bash "$1/install-site.sh" "${@:2}" >"$tmp/out" 2>&1
}

maintenance() {
  SETTINGS_ROOT="$tmp/241-apps" NGINX_BIN="$tmp/bin/nginx" SYSTEMCTL_BIN="$tmp/bin/systemctl" bash infra/host/maintenance.sh "$@"
}

files() {
  (cd "$tmp" && find nginx 241-apps backup \( -type f -o -type l \) -exec sha256sum {} + 2>/dev/null | sort)
}

mkdir -p "$tmp/bin" "$tmp/nginx"/{sites-available,sites-enabled,snippets} "$tmp/241-apps" "$tmp/backup"
chmod 700 "$tmp/241-apps"
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj "/CN=$domain" -keyout "$tmp/nginx/origin.key" -out "$tmp/nginx/origin.pem" 2>/dev/null
chmod 644 "$tmp/nginx/origin.key"
cat >"$tmp/nginx/nginx.conf" <<'CONF'
events {
    worker_connections 2048;
}
stream {
    server {
        listen 127.0.0.1:8082;
        proxy_pass gateway:8080;
    }
}
http {
    server {
        listen 127.0.0.1:8083;
        default_type text/html;
        return 200 '<body>dev gateway for $host</body>';
    }
    include /etc/nginx/sites-enabled/*;
}
CONF
cat >"$tmp/nginx/sites-available/241-apps" <<'CONF'
server {
    listen 443 ssl http2;
    ssl_certificate     /etc/nginx/origin.pem;
    ssl_certificate_key /etc/nginx/origin.key;
    include snippets/cloudflare-only.conf;
    location / {
        return 200 "old site";
    }
}
CONF
ln -s ../sites-available/241-apps "$tmp/nginx/sites-enabled/241-apps"
cat >"$tmp/bin/nginx" <<SHIM
#!/usr/bin/env bash
exec docker exec "$id-host" nginx "\$@"
SHIM
cat >"$tmp/bin/systemctl" <<SHIM
#!/usr/bin/env bash
[[ "\$*" == "reload nginx" ]] || exit 1
echo reload >>"$tmp/reloads"
docker exec "$id-host" nginx -s reload 2>/dev/null
sleep 0.5
SHIM
chmod +x "$tmp/bin"/*
: >"$tmp/reloads"

start_upstreams
start_gateway
printf 'allow %s;\ndeny all;\n' "$(docker network inspect -f '{{(index .IPAM.Config 0).Gateway}}' "$id")" >"$tmp/nginx/snippets/cloudflare-only.conf"
started+=("$id-host")
docker run -d --name "$id-host" --network "$id" -p 127.0.0.1::443 -v "$tmp/nginx:/etc/nginx:z" -v "$tmp/241-apps:/etc/241-apps:z" "$host_image" >/dev/null
port="$(docker port "$id-host" 443 | head -1 | sed 's/.*://')"
wait_for ask "$domain" / || fail "the host nginx did not start"
expect "old site" "$(<"$tmp/body")" "old site"

before="$(files)"
install_site infra/host --dry-run || fail "the dry run failed: $(<"$tmp/out")"
expect "dry run" "$(files)" "$before"
grep -q "$exam" "$tmp/out" || fail "the dry run does not show the new site"

mkdir "$tmp/broken"
cp -r infra/host infra/hosts.json infra/environment.sh "$tmp/broken/"
echo "no such directive;" >>"$tmp/broken/host/site.conf.in"
if install_site "$tmp/broken/host"; then fail "a broken template was installed"; fi
expect "site after a broken template" "$(sha256sum <"$tmp/nginx/sites-available/241-apps")" "$(grep 'sites-available/241-apps' <<<"$before" | cut -c1-64)  -"
ask "$domain" / >/dev/null
expect "answer after a broken template" "$(<"$tmp/body")" "old site"
expect "reloads" "$(wc -l <"$tmp/reloads")" 0

if maintenance on >"$tmp/out" 2>&1; then fail "the switch claims to work without the new site"; fi
[[ ! -e "$tmp/241-apps/maintenance.on" ]] || fail "a refused switch is on"

install_site infra/host || fail "installing failed: $(<"$tmp/out")"
expect "folder mode" "$(stat -c %a "$tmp/241-apps" "$tmp/241-apps/nginx" | paste -sd' ')" "755 755"
grep -rq "old site" "$tmp/backup" || fail "the previous site was not kept"
expect "reloads" "$(wc -l <"$tmp/reloads")" 1
installed="$(files)"
install_site infra/host || fail "the second run failed"
expect "second run" "$(files)" "$installed"
expect "reloads after the second run" "$(wc -l <"$tmp/reloads")" 1

expect "open" "$(ask "$exam" /)" 200
expect "page" "$(<"$tmp/body")" "page of exam-web"
expect "always https" "$(header strict-transport-security)" max-age=31536000
expect "503 of a service" "$(ask "$exam" /auth/broken)" 503
expect "body of a service" "$(json message <"$tmp/body")" "from the service"
for path in "/pemeliharaan/masuk" "/pemeliharaan/masuk?kunci=" "/pemeliharaan/masuk?kunci=0"; do
  expect "$path without a key file" "$(ask "$exam" "$path")" 404
done

expect "chain" "$(ask "$academic" /students -H 'Sec-Fetch-Mode: cors' -H 'X-Forwarded-For: 9.9.9.9, 1.2.3.4')" 200
expect "address third from the end" "$(json forwardedFor <"$tmp/body" | awk -F', ' '{ print $(NF - 2) }')" 1.2.3.4
expect "protocol" "$(json proto <"$tmp/body")" https
head -c 9000000 /dev/zero >"$tmp/nine"
head -c 12000000 /dev/zero >"$tmp/twelve"
expect "9 MB" "$(ask "$academic" /students/import --data-binary "@$tmp/nine")" 200
expect "size that arrives" "$(json size <"$tmp/body")" 9000000
expect "12 MB" "$(ask "$academic" /students/import --data-binary "@$tmp/twelve")" 413

login() {
  local count="$1" address="$2" path="$3"
  for _ in $(seq "$count"); do
    printf 'url = "https://%s:%s%s"\noutput = "/dev/null"\n' "$exam" "$port" "$path"
  done >"$tmp/urls"
  curl -sk --parallel --parallel-immediate --parallel-max "$count" -X POST -H "CF-Connecting-IP: $address" \
    --resolve "$exam:$port:127.0.0.1" -w '%{http_code}\n' -K "$tmp/urls" | sort | uniq -c | awk '{ print $2 "=" $1 }' | paste -sd' '
}
for _ in $(seq 160); do
  printf 'url = "https://%s/auth/login"\noutput = "/dev/null"\n' "$exam"
done | docker exec -i "$id-echo" \
  curl -sk --parallel --parallel-immediate --parallel-max 160 -X POST -H 'CF-Connecting-IP: 203.0.113.20' \
  --resolve "$exam:443:$(docker inspect -f "{{(index .NetworkSettings.Networks \"$id\").IPAddress}}" "$id-host")" -w '%{http_code}\n' -K - >"$tmp/outside"
expect "requests from outside Cloudflare" "$(grep -cE '^(403|429)$' "$tmp/outside")" 160
expect "the visitor whose address they used" "$(login 90 203.0.113.20 /auth/login)" 200=90

expect "160 logins at once from one school" "$(login 160 203.0.113.7 /auth/login)" 200=160
for n in $(seq 420); do
  printf 'url = "https://%s:%s/sso/login"\noutput = "%s"\n' "$exam" "$port" "$tmp/login-$n"
done >"$tmp/urls"
curl -sk --parallel --parallel-immediate --parallel-max 420 --max-time 3 -X POST -H 'CF-Connecting-IP: 203.0.113.9' \
  --resolve "$exam:$port:127.0.0.1" -w '%{http_code} %{content_type} %{filename_effective}\n' -K "$tmp/urls" >"$tmp/logins" || true
let_in="$(grep -c '^200 ' "$tmp/logins" || true)"
refused="$(grep -c '^429 ' "$tmp/logins" || true)"
((let_in >= 100 && let_in < 200 && refused >= 60)) || fail "420 logins at once: $let_in let in within 3 s, $refused refused"
read -r _ type file < <(grep '^429 ' "$tmp/logins")
expect "code of the refusal" "$(json code <"$file")" TOO_MANY_REQUESTS
expect "type of the refusal" "$type" application/json
expect "another address" "$(login 20 203.0.113.8 /auth/login)" 200=20
expect "refresh" "$(login 160 203.0.113.9 /auth/refresh)" 200=160

link="$(maintenance on '<b>pukul 12.00</b> & "nanti"' | grep -oE 'https://\S+')"
key="${link##*=}"
[[ "$link" == "https://$domain/pemeliharaan/masuk?kunci=$key" && "$key" =~ ^[0-9a-f]{32}$ ]] || fail "link: $link"
expect "mode of the key" "$(stat -c %a "$tmp/241-apps/nginx/tester.map")" 600
maintenance status | grep -qF "$link" || fail "status does not show the link"
while read -r host; do
  for method in GET POST; do
    expect "closed $method $host" "$(ask "$host" /auth/login -X "$method")" 503
    expect "retry" "$(header retry-after)" 3600
    grep -q "Sedang Pemeliharaan" "$tmp/body" || fail "$host does not show the page"
  done
done < <(python3 -c 'import json
for app in json.load(open("infra/hosts.json"))["apps"].values():
    if "host" in app: print(*[app["host"], *app.get("redirects", [])], sep="\n")')
grep -qF 'Perkiraan selesai: &lt;b&gt;pukul 12.00&lt;/b&gt; &amp; &quot;nanti&quot;.' "$tmp/body" || fail "the time is missing or not escaped"
if grep -qE '(src|href)=|@import|url\(' "$tmp/body"; then fail "the page loads something from outside"; fi
expect "the page itself" "$(ask "$exam" /pemeliharaan/halaman)" 404

for path in "/pemeliharaan/masuk" "/pemeliharaan/masuk?kunci=" "/pemeliharaan/masuk?kunci=${key/[0-9a-f]/z}"; do
  expect "wrong key" "$(ask "$exam" "$path")" 404
done
expect "right key" "$(ask "$domain" "/pemeliharaan/masuk?kunci=$key" -c "$tmp/jar")" 302
expect "tester on another host" "$(ask "$exam" / -b "$tmp/jar")" 200
for cookie in "" 1 "${key/[0-9a-f]/z}"; do
  expect "made-up cookie" "$(ask "$exam" / -H "Cookie: mts241_tester=$cookie")" 503
done
expect "without a cookie" "$(ask "$exam" /)" 503

maintenance on >/dev/null
expect "old cookie after a new key" "$(ask "$exam" / -b "$tmp/jar")" 503
if grep -q "Perkiraan selesai" "$tmp/body"; then fail "an old time is still shown"; fi
maintenance off >/dev/null
expect "open again" "$(ask "$exam" /)" 200
[[ ! -e "$tmp/241-apps/nginx/tester.map" && ! -e "$tmp/241-apps/maintenance.on" ]] || fail "off left a file behind"
maintenance status | grep -q "open" || fail "status after off"
if maintenance 2>/dev/null; then fail "a missing word is accepted"; fi

dev="$tmp/241-apps-dev/infra"
mkdir -p "$dev"
cp -r infra/host infra/hosts.json infra/environment.sh infra/dev-site.conf "$dev/"
production="$(sha256sum <"$tmp/nginx/sites-available/241-apps")"
install_site "$dev/host" --dry-run || fail "the dry run of the dev site failed: $(<"$tmp/out")"
grep -q "dev-exam" "$tmp/out" || fail "the dry run does not show the dev site"
[[ ! -e "$tmp/nginx/sites-available/241-apps-dev" ]] || fail "the dry run wrote the dev site"
echo "no such directive;" >>"$dev/host/dev-site.conf.in"
if install_site "$dev/host"; then fail "a broken dev template was installed"; fi
[[ ! -e "$tmp/nginx/sites-enabled/241-apps-dev" ]] || fail "a broken dev site stays enabled"
cp infra/host/dev-site.conf.in "$dev/host/"
install_site "$dev/host" || fail "installing the dev site failed: $(<"$tmp/out")"
expect "site of production" "$(sha256sum <"$tmp/nginx/sites-available/241-apps")" "$production"
maintenance on >/dev/null
while read -r host; do
  expect "$host while production is closed" "$(ask "$host" /)" 200
  grep -q "dev gateway for $host" "$tmp/body" || fail "$host does not reach the dev gateway"
  grep -q "Situs percobaan" "$tmp/body" || fail "$host has no mark"
  expect "robots" "$(header x-robots-tag)" "noindex, nofollow"
done < <(python3 -c 'import json
for app in json.load(open("infra/hosts.json"))["apps"].values(): print(app["dev"])')
expect "production" "$(ask "$exam" /)" 503
maintenance off >/dev/null
expect "production is open" "$(ask "$exam" /)" 200
expect "page of production" "$(<"$tmp/body")" "page of exam-web"

echo PASS
