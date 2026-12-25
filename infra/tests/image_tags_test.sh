#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "${BASH_SOURCE[0]}")/../scripts" && pwd)/image-tags.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.test
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.test

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

commit() {
  local file
  for file in "$@"; do
    mkdir -p "$(dirname "$file")"
    echo "$RANDOM$RANDOM" >>"$file"
  done
  git add -A
  git commit -qm change
}

expect_changes() {
  local expected="$1" changed
  "$script" >"$tmp/after"
  changed="$( (diff "$tmp/before" "$tmp/after" || true) | sed -n 's/^> \(.*\)_TAG=.*/\1/p' | tr '\n' ' ')"
  [[ "$changed" == "$expected" ]] || fail "$2: changed '$changed', expected '$expected'"
  mv "$tmp/after" "$tmp/before"
}

mkdir "$tmp/repo"
cd "$tmp/repo"
git init -q
mkdir -p infra/scripts
cp "$script" infra/scripts/
script="$tmp/repo/infra/scripts/image-tags.sh"
commit Cargo.toml Cargo.lock rust-toolchain.toml crates/core/lib.rs services/Dockerfile .dockerignore \
  services/identity-service/main.rs services/exam-service/main.rs \
  package.json bun.lock bunfig.toml packages/ui/index.ts packages/vite-config/service-routes.js apps/Dockerfile apps/nginx.conf \
  apps/employee-web/index.html apps/exam-web/index.html infra/gateway/nginx.conf infra/hosts.json docs/readme.md

"$script" >"$tmp/before"
"$script" HEAD | cmp - "$tmp/before" || fail "two runs differ"
[[ "$(cut -d= -f1 "$tmp/before" | tr '\n' ' ')" == "EXAM_SERVICE_TAG IDENTITY_SERVICE_TAG EMPLOYEE_WEB_TAG EXAM_WEB_TAG GATEWAY_TAG " ]] || fail "names: $(cat "$tmp/before")"
grep -vqE '^[A-Z_]+_TAG=[0-9a-f]{16}$' "$tmp/before" && fail "format: $(cat "$tmp/before")"

first="$(git rev-parse HEAD)"
commit services/exam-service/main.rs
expect_changes "EXAM_SERVICE " "one service"
commit crates/core/lib.rs
expect_changes "EXAM_SERVICE IDENTITY_SERVICE " "a shared crate"
commit packages/ui/index.ts
expect_changes "EMPLOYEE_WEB EXAM_WEB " "packages/ui"
commit packages/vite-config/service-routes.js
expect_changes "EMPLOYEE_WEB EXAM_WEB GATEWAY " "the route map"
commit infra/hosts.json
expect_changes "GATEWAY " "the addresses"
commit docs/readme.md
expect_changes "" "docs"
echo dirty >>services/exam-service/main.rs
echo new >services/exam-service/new.rs
expect_changes "" "an uncommitted change"
(cd services && "$script") | cmp - "$tmp/before" || fail "the result depends on the current folder"
git checkout -q services
rm services/exam-service/new.rs
[[ "$("$script" "$first" | grep '^EXAM_SERVICE')" != "$(grep '^EXAM_SERVICE' "$tmp/before")" ]] || fail "the commit argument is ignored"

git rm -q bunfig.toml
git commit -qm remove
if "$script" >"$tmp/out" 2>"$tmp/err"; then fail "a missing input is accepted"; fi
grep -q 'bunfig.toml' "$tmp/err" || fail "the missing input is not named: $(cat "$tmp/err")"
if "$script" no-such-commit >"$tmp/out" 2>&1; then fail "an unknown commit is accepted"; fi

echo PASS
