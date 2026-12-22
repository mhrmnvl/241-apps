#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib.sh"

remote="$tmp/remote"

: >"$PG_CALLS"
if BACKUP_RCLONE_REMOTE="" backup; then fail "missing remote accepted"; fi
[[ ! -s $PG_CALLS ]] || fail "pg_dump ran without a remote"

: >"$tmp/blocked"
export BACKUP_DATE=2026-12-31
if BACKUP_RCLONE_REMOTE=":local:$tmp/blocked/x" backup; then fail "unreachable remote exits zero"; fi
[[ -s $BACKUP_ROOT/$BACKUP_DATE/$db_a.dump.age && -s $BACKUP_ROOT/$BACKUP_DATE/$db_a.dump ]] || fail "local files removed while offline"

mkdir -p "$remote/daily/2026-12-02" "$remote/daily/2026-12-03" "$remote/monthly/2026-01" "$remote/monthly/2026-02" "$remote/objects-versions/2026-12-02"
for dir in "$remote"/daily/* "$remote"/monthly/* "$remote"/objects-versions/*; do echo x >"$dir/x"; done
mkdir -p "$tmp/s3"
echo one >"$tmp/s3/doc"
export BACKUP_S3_SOURCE="$tmp/s3"

export BACKUP_DATE=2027-01-01
backup || fail "run exits non-zero"
[[ -s $remote/daily/2026-12-31/$db_a.dump.age ]] || fail "offline day not uploaded later"
[[ -s $remote/daily/2027-01-01/SHA256SUMS ]] || fail "checksums not uploaded"
[[ -z $(cd "$remote" && compgen -G '*/*/*.dump') && -z $(cd "$remote" && compgen -G '*/*/*.partial') ]] || fail "plain dump uploaded"
[[ -s $remote/monthly/2027-01/$db_b.dump.age ]] || fail "monthly copy missing"
[[ ! -e $remote/daily/2026-12-02 && -d $remote/daily/2026-12-03 ]] || fail "daily retention"
[[ ! -e $remote/monthly/2026-01 && -d $remote/monthly/2026-02 ]] || fail "monthly retention"
[[ ! -e $remote/objects-versions/2026-12-02 ]] || fail "object version retention"
[[ $(cat "$remote/objects/doc") == one ]] || fail "objects not synced"

monthly=$(sha256sum "$remote/monthly/2027-01/$db_a.dump.age")
echo two-changed >"$tmp/s3/doc"
backup || fail "second run exits non-zero"
[[ $(sha256sum "$remote/monthly/2027-01/$db_a.dump.age") == "$monthly" ]] || fail "monthly copy replaced"
[[ $(cat "$remote/objects-versions/2027-01-01/doc") == one ]] || fail "old object version not kept"

mv "$tmp/bin" "$tmp/shims"
mkdir "$tmp/bin"
cp "$tmp/shims"/* "$tmp/bin"
export REAL_RCLONE
REAL_RCLONE=$(command -v rclone)
cat >"$tmp/bin/rclone" <<'SHIM'
#!/usr/bin/env bash
if [[ $1 == lsf && $2 == */monthly/2027-01 ]]; then
  [[ -z ${LSF_BROKEN:-} ]] || exit 1
  echo SHA256SUMS
  sleep 1
  echo "late.dump.age"
  exit 0
fi
exec "$REAL_RCLONE" "$@"
SHIM
chmod +x "$tmp/bin/rclone"

monthly=$(sha256sum "$remote/monthly/2027-01/$db_a.dump.age")
backup || fail "run with a slow listing exits non-zero"
[[ $(sha256sum "$remote/monthly/2027-01/$db_a.dump.age") == "$monthly" ]] || fail "monthly copy replaced after a slow listing"
if LSF_BROKEN=1 backup; then fail "listing error ignored"; fi
[[ $(sha256sum "$remote/monthly/2027-01/$db_a.dump.age") == "$monthly" ]] || fail "monthly copy replaced after a listing error"

echo PASS
