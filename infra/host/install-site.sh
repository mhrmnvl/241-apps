#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
nginx_dir="${NGINX_DIR:-/etc/nginx}"
settings_root="${SETTINGS_ROOT:-/etc/241-apps}"
backup="${NGINX_BACKUP_DIR:-/var/backups/241-apps/nginx-previous}"
nginx="${NGINX_BIN:-nginx}"
systemctl="${SYSTEMCTL_BIN:-systemctl}"
site="$nginx_dir/sites-available/241-apps"
link="$nginx_dir/sites-enabled/241-apps"
new="$(mktemp)"
trap 'rm -f "$new"' EXIT

if [[ ! -f "$site" ]]; then
  echo "missing $site: the certificate paths are read from the current site" >&2
  exit 1
fi

python3 - "$site" "$here/site.conf.in" "$here/../hosts.json" >"$new" <<'PY'
import json
import re
import sys

current, template, hosts = (open(name).read() for name in sys.argv[1:4])
hosts = json.loads(hosts)


def directive(name, value):
    found = re.search(r"^\s*%s\s+(%s);" % (name, value), current, re.M)
    if not found:
        sys.exit("the current site has no %s" % name)
    return found.group(1)


names = [name for app in hosts["apps"].values() for name in [app["host"], *app.get("redirects", [])]]
values = {
    "@SERVER_NAMES@": " ".join(sorted(names)),
    "@DOMAIN@": hosts["domain"],
    "@CERTIFICATE@": directive("ssl_certificate", r"[^;\s]+"),
    "@CERTIFICATE_KEY@": directive("ssl_certificate_key", r"[^;\s]+"),
    "@CLOUDFLARE_ONLY@": directive("include", r"[^;\s]*cloudflare-only[^;\s]*"),
}
for name, value in values.items():
    template = template.replace(name, value)
sys.stdout.write(template)
PY

if [[ "${1:-}" == --dry-run ]]; then
  diff -u "$site" "$new" || true
  exit 0
fi

install -d -m 755 "$settings_root" "$settings_root/nginx"
if [[ ! -e "$settings_root/nginx/maintenance.html" ]]; then
  sed '/@ESTIMATE@/d' "$here/maintenance.html" | install -m 644 /dev/stdin "$settings_root/nginx/maintenance.html"
fi

if cmp -s "$new" "$site" && [[ -e "$link" ]]; then
  echo "the site is up to date"
  exit 0
fi

install -d -m 700 "$backup"
previous="$backup/241-apps.$(date +%Y%m%d-%H%M%S)"
cp -p "$site" "$previous"
was_enabled=true
if [[ ! -e "$link" ]]; then
  was_enabled=false
  ln -s ../sites-available/241-apps "$link"
fi
cat "$new" >"$site"

if ! "$nginx" -t; then
  cat "$previous" >"$site"
  $was_enabled || rm "$link"
  echo "nginx refused the new site; the previous one is back and nginx was not reloaded" >&2
  exit 1
fi
"$systemctl" reload nginx
echo "the site is active; the previous one is $previous"
