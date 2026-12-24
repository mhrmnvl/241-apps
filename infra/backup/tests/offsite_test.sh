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

old_time=T013000
mkdir -p "$remote/daily/2026-12-02$old_time" "$remote/daily/2026-12-03$old_time" "$remote/monthly/2026-01-31$old_time" "$remote/monthly/2026-02-01$old_time" "$remote/objects-versions/2026-12-02$old_time"
for dir in "$remote"/daily/* "$remote"/monthly/* "$remote"/objects-versions/*; do echo x >"$dir/x"; done
mkdir -p "$tmp/s3"
echo one >"$tmp/s3/doc"
export BACKUP_S3_SOURCE="$tmp/s3"

run_folder() {
  local name
  name=$(<"$BACKUP_ROOT/$1/.run")
  [[ $name =~ ^$1T[0-9]{6}$ ]] || fail "folder name '$name' has no time"
  echo "$name"
}

locked_files() {
  (cd "$remote" && sha256sum daily/*/* monthly/*/* objects-versions/*/*)
}

export BACKUP_DATE=2027-01-01
backup || fail "run exits non-zero"
offline=$(run_folder 2026-12-31)
first=$(run_folder 2027-01-01)
[[ -s $remote/daily/$offline/$db_a.dump.age ]] || fail "offline day not uploaded later"
[[ -s $remote/daily/$first/SHA256SUMS ]] || fail "checksums not uploaded"
[[ -z $(cd "$remote" && compgen -G '*/*/*.dump') && -z $(cd "$remote" && compgen -G '*/*/*.partial') ]] || fail "plain dump uploaded"
[[ -s $remote/monthly/$first/$db_b.dump.age && -s $remote/monthly/$first/SHA256SUMS ]] || fail "monthly copy missing"
[[ ! -e $remote/daily/2026-12-02$old_time && -d $remote/daily/2026-12-03$old_time ]] || fail "daily retention"
[[ ! -e $remote/monthly/2026-01-31$old_time && -d $remote/monthly/2026-02-01$old_time ]] || fail "monthly retention"
[[ ! -e $remote/objects-versions/2026-12-02$old_time ]] || fail "object version retention"
[[ $(cat "$remote/objects/doc") == one ]] || fail "objects not synced"

for text in two-changed three-changed-again; do
  locked_files >"$tmp/locked" 2>/dev/null || true
  before=$(cat "$remote/objects/doc")
  echo "$text" >"$tmp/s3/doc"
  sleep 1
  backup || fail "another run on the same day exits non-zero"
  again=$(run_folder 2027-01-01)
  (cd "$remote" && sha256sum --quiet -c "$tmp/locked") || fail "a run on the same day changed files that the bucket locks"
  (cd "$remote/daily/$again" && sha256sum --quiet -c SHA256SUMS) || fail "the run at $again is not complete offsite"
  [[ $(cat "$remote/objects-versions/$again/doc") == "$before" ]] || fail "old object version not kept"
done
[[ $(cd "$remote/monthly" && compgen -G '2027-01*' | wc -l) == 1 ]] || fail "second copy for the same month"

rm "$remote/monthly/$first/SHA256SUMS"
locked_files >"$tmp/locked" 2>/dev/null || true
sleep 1
backup || fail "run after a broken monthly copy exits non-zero"
again=$(run_folder 2027-01-01)
(cd "$remote" && sha256sum --quiet -c "$tmp/locked") || fail "a broken monthly copy was changed"
(cd "$remote/monthly/$again" && sha256sum --quiet -c SHA256SUMS) || fail "broken monthly copy not made again"

mv "$tmp/bin" "$tmp/shims"
mkdir "$tmp/bin"
cp "$tmp/shims"/* "$tmp/bin"
export REAL_RCLONE
REAL_RCLONE=$(command -v rclone)
cat >"$tmp/bin/rclone" <<'SHIM'
#!/usr/bin/env bash
if [[ $1 == lsf && $* == *SHA256SUMS* && $* == */monthly* ]]; then
  exit 1
fi
exec "$REAL_RCLONE" "$@"
SHIM
chmod +x "$tmp/bin/rclone"

if backup; then fail "listing error ignored"; fi
[[ $(cd "$remote/monthly" && compgen -G '2027-01*' | wc -l) == 2 ]] || fail "monthly copy made after a listing error"

echo PASS
