#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
root="${DEPLOY_ROOT:-$here}"
source "$here/infra/environment.sh" "$root"
branch="${RELEASE_BRANCH:-main}"
read -r -a words <<<"${SSH_ORIGINAL_COMMAND:-}" || true

if [[ "${#words[@]}" -ne 1 ]]; then
  echo "usage: <40-character commit>" >&2
  exit 2
fi
commit="${words[0]}"
if [[ ! "$commit" =~ ^[0-9a-f]{40}$ ]]; then
  echo "invalid commit" >&2
  exit 2
fi

exec 9>"$root/.git/deploy.lock"
if ! flock -w 900 9; then
  echo "another deploy is still running" >&2
  exit 1
fi

cd "$root"
git fetch --quiet --prune --tags origin
if ! git merge-base --is-ancestor "$commit" "origin/$branch" 2>/dev/null; then
  echo "$commit is not on origin/$branch" >&2
  exit 2
fi
if ! git cat-file -e "$commit:infra/scripts/image-tags.sh" 2>/dev/null; then
  echo "$commit is from the old system and has no images here" >&2
  exit 2
fi
if [[ -n "$(git status --porcelain --untracked-files=no)" ]]; then
  echo "$root has changed files; put them back first" >&2
  exit 1
fi
git checkout --quiet --detach "$commit"

log="$root/.git/deploy.log"
: >"$log"
setsid infra/scripts/deploy.sh >"$log" 2>&1 </dev/null &
deploy=$!
tail -n +1 -f --pid="$deploy" "$log" 9>&- &
follow=$!
code=0
wait "$deploy" || code=$?
wait "$follow" || true
exit "$code"
