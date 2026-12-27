#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$here/../environment.sh" "$(cd "$here/../.." && pwd)"
name="${COMPOSE_PROJECT_NAME:-241-apps}"
template=site.conf.in
[[ "$name" == 241-apps ]] || template=dev-site.conf.in
nginx_dir="${NGINX_DIR:-/etc/nginx}"
settings_root="${SETTINGS_ROOT:-/etc/241-apps}"
backup="${NGINX_BACKUP_DIR:-/var/backups/241-apps/nginx-previous}"
nginx="${NGINX_BIN:-nginx}"
systemctl="${SYSTEMCTL_BIN:-systemctl}"
production="$nginx_dir/sites-available/241-apps"
site="$nginx_dir/sites-available/$name"
link="$nginx_dir/sites-enabled/$name"
new="$(mktemp)"
trap 'rm -f "$new"' EXIT

if [[ ! -f "$production" ]]; then
  echo "missing $production: the certificate paths are read from the current site" >&2
  exit 1
fi

python3 - "$production" "$here/$template" "$here/../hosts.json" >"$new" <<'PY'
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


apps = hosts["apps"].values()
if sys.argv[2].endswith("/dev-site.conf.in"):
    names = [app["dev"] for app in apps]
else:
    names = [name for app in apps if "host" in app for name in [app["host"], *app.get("redirects", [])]]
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
  diff -uN "$site" "$new" || true
  exit 0
fi

if [[ "$name" == 241-apps ]]; then
  install -d -m 755 "$settings_root" "$settings_root/nginx"
fi
if [[ "$name" == 241-apps && ! -e "$settings_root/nginx/maintenance.html" ]]; then
  sed '/@ESTIMATE@/d' "$here/maintenance.html" | install -m 644 /dev/stdin "$settings_root/nginx/maintenance.html"
fi

if cmp -s "$new" "$site" && [[ -e "$link" ]]; then
  echo "the site is up to date"
  exit 0
fi

install -d -m 700 "$backup"
[[ -e "$site" ]] || : >"$site"
previous="$backup/$name.$(date +%Y%m%d-%H%M%S)"
cp -p "$site" "$previous"
was_enabled=true
if [[ ! -e "$link" ]]; then
  was_enabled=false
  ln -s "../sites-available/$name" "$link"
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
