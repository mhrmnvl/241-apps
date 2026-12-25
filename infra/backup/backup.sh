#!/usr/bin/env bash
set -euo pipefail
umask 077

here="$(dirname "${BASH_SOURCE[0]}")"
source "$here/lib/offsite.sh"
source "$here/lib/notify.sh"

problems=()
on_exit() {
  local status=$?
  ((status == 0)) || notify "241-apps backup failed on $(uname -n): ${problems[*]:-exit status $status}"
}
trap on_exit EXIT
trap 'exit 143' TERM INT HUP

root="${BACKUP_ROOT:-/var/backups/241-apps}"
keep="${BACKUP_KEEP_DAYS:-14}"
day="${BACKUP_DATE:-$(TZ="${TZ:-Asia/Jakarta}" date +%F)}"
run="${day}T$(TZ="${TZ:-Asia/Jakarta}" date +%H%M%S)"
recipient="${BACKUP_AGE_RECIPIENT:-}"
remote="${BACKUP_RCLONE_REMOTE:-}"
read -ra databases <<<"${BACKUP_DATABASES:-identity academic student employee presence inventory portal admission assessment exam finance correspondence counseling library}"
read -ra as_postgres <<<"${BACKUP_AS_POSTGRES:-}"

if [[ -z $recipient ]] || ! age -r "$recipient" </dev/null >/dev/null; then
  problems+=("BACKUP_AGE_RECIPIENT is missing or invalid")
  echo "BACKUP_AGE_RECIPIENT is missing or invalid" >&2
  exit 1
fi

if [[ -z $remote ]]; then
  problems+=("BACKUP_RCLONE_REMOTE is missing")
  echo "BACKUP_RCLONE_REMOTE is missing" >&2
  exit 1
fi

if ((${#databases[@]} == 0)); then
  problems+=("BACKUP_DATABASES is empty")
  echo "BACKUP_DATABASES is empty" >&2
  exit 1
fi

target="$root/$day"
install -d -m 700 "$root" "$target"
echo "$run" >"$target/.run"

dump() {
  local db="$1" out="$target/$1.dump"
  "${as_postgres[@]}" pg_dump --format=custom --dbname="$db" >"$out.partial" &&
    "${as_postgres[@]}" pg_restore --list <"$out.partial" >/dev/null &&
    age -r "$recipient" -o "$out.age.partial" "$out.partial" &&
    mv "$out.age.partial" "$out.age" &&
    mv "$out.partial" "$out"
}

failed=0
for db in "${databases[@]}"; do
  if dump "$db"; then
    echo "dumped $db"
  else
    rm -f "$target/$db.dump.partial" "$target/$db.dump.age.partial"
    echo "FAILED $db" >&2
    problems+=("dump $db")
    failed=1
  fi
done

(
  cd "$target"
  shopt -s nullglob
  files=(*.dump.age)
  ((${#files[@]} == 0)) || sha256sum "${files[@]}" >SHA256SUMS
)

if ! offsite_upload; then
  echo "FAILED offsite upload" >&2
  problems+=("offsite upload")
  failed=1
fi

((failed == 0)) || exit 1

if [[ $(date -d "$day" +%u) == 7 ]] && ! bash "$here/restore-test.sh" "$target"; then
  problems+=("restore test")
  exit 1
fi

offsite_monthly
rm -f "$target"/*.dump
offsite_prune

cutoff="$(date -d "$day - $((keep - 1)) days" +%F)"
for dir in "$root"/*/; do
  name="$(basename "$dir")"
  [[ $name =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || continue
  if [[ $name < $cutoff ]]; then
    rm -rf -- "${root:?}/$name"
    echo "removed $name"
  fi
done

if ! bytes=$(offsite_bytes) || [[ -z $bytes ]]; then
  echo "FAILED offsite size" >&2
  problems+=("offsite size")
  exit 1
fi
if ((bytes > ${BACKUP_WARN_GB:-8} * 1000000000)); then
  notify "241-apps backup uses $((bytes / 1000000000)).$((bytes / 100000000 % 10)) GB offsite. R2 is free up to 10 GB."
fi
