#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
settings_root="${SETTINGS_ROOT:-/etc/241-apps}"
nginx="${NGINX_BIN:-nginx}"
systemctl="${SYSTEMCTL_BIN:-systemctl}"
switch="$settings_root/maintenance.on"
keys="$settings_root/nginx/tester.map"

print_link() {
  python3 - "$here/../hosts.json" "$keys" <<'PY'
import json
import sys

domain = json.load(open(sys.argv[1]))["domain"]
key = open(sys.argv[2]).read().split()[0]
print("tester link: https://%s/pemeliharaan/masuk?kunci=%s" % (domain, key))
PY
}

write_page() {
  python3 - "$here/maintenance.html" "$1" <<'PY' | install -m 644 /dev/stdin "$settings_root/nginx/maintenance.html"
import html
import sys

for line in open(sys.argv[1], encoding="utf-8"):
    if "@ESTIMATE@" not in line:
        sys.stdout.write(line)
    elif sys.argv[2]:
        sys.stdout.write(line.replace("@ESTIMATE@", html.escape(sys.argv[2])))
PY
}

case "${1:-}" in
  on)
    if ! "$nginx" -T 2>/dev/null | grep 'maintenance\.on' >/dev/null; then
      echo "nginx does not use the new site, so the switch does nothing; run install-site.sh first" >&2
      exit 1
    fi
    write_page "${2:-}"
    key="$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
    echo "$key 1;" | install -m 600 /dev/stdin "$keys"
    "$nginx" -t
    "$systemctl" reload nginx
    touch "$switch"
    echo "all addresses show the maintenance page"
    print_link
    ;;
  off)
    rm -f "$switch" "$keys"
    "$systemctl" reload nginx
    echo "all addresses are open"
    ;;
  status)
    if [[ -e "$switch" ]]; then
      echo "closed since $(date -r "$switch" '+%F %T')"
      print_link
    else
      echo "open"
    fi
    ;;
  *)
    echo 'usage: maintenance.sh on ["<perkiraan selesai>"] | off | status' >&2
    exit 2
    ;;
esac
