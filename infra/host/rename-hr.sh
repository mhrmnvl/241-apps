#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
settings_root="${SETTINGS_ROOT:-/etc/241-apps}"
settings="$settings_root/services"
kept="$settings_root/services-before-employee"
old="$settings/hr-service.env"
new="$settings/employee-service.env"
read -ra psql <<<"${RENAME_PSQL:-sudo -n -u postgres psql}"

die() {
  echo "rename-hr: $1; nothing was changed" >&2
  exit 1
}

query() {
  "${psql[@]}" -X -q -A -t -v ON_ERROR_STOP=1 -d postgres -c "$1" </dev/null
}

[[ -f "$old" ]] || die "$old does not exist"
[[ ! -e "$new" ]] || die "$new exists already"
[[ ! -e "$kept" ]] || die "$kept exists already"
grep -qE "^DATABASE_URL=.*/hr'?$" "$old" || die "DATABASE_URL in $old does not end with /hr"
found="$(query "SELECT string_agg(datname, ' ') FROM pg_database WHERE datname IN ('hr', 'employee')")"
[[ "$found" == hr ]] || die "the database hr must exist and employee must not"

cp -a "$settings" "$kept"
running="$(docker ps -q --filter label=com.docker.compose.service=hr-service)"
if [[ -n "$running" ]]; then
  xargs docker stop <<<"$running" >/dev/null
fi
query "ALTER DATABASE hr RENAME TO employee"
mv "$old" "$new"
sed -i -E "/^DATABASE_URL=/s#/hr('?)\$#/employee\1#" "$new"
if [[ -f "$settings_root/backup.env" ]]; then
  sed -i -E '/^BACKUP_DATABASES=/s/\bhr\b/employee/' "$settings_root/backup.env"
fi
"$here/../scripts/write-env.py" --new "$settings"
echo "renamed; the employee service is off until the next deploy, so start it now"
