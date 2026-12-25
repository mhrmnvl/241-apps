#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

step="$(bun -e 'const f = Bun.YAML.parse(await Bun.file(process.argv[1]).text()); process.stdout.write(f.jobs.plan.steps.find((s) => s.id === "plan").run)' "$root/.github/workflows/validate.yml")"

git_t() {
  git -c user.name=t -c user.email=t@t.invalid "$@"
}

mkdir -p "$work/scripts" "$work/apps/employee-web" "$work/apps/library-web"
cp "$root/scripts/affected-apps.mjs" "$work/scripts/"
touch "$work/apps/employee-web/x" "$work/apps/library-web/x"
touch "$work/apps/employee-web/package.json" "$work/apps/library-web/package.json"
cd "$work"
git init -q -b main
git add -A
git_t commit -qm base
base="$(git rev-parse HEAD)"

failed=0

check() {
  local name="$1" event="$2" run_fe="$3" fe_apps="$4" run_infra="$5" file
  shift 5
  git checkout -q -B case "$base"
  for file in "$@"; do
    mkdir -p "$(dirname "$file")"
    echo changed > "$file"
  done
  git add -A
  git_t commit -qm change --allow-empty
  : > "$work.out"
  EVENT="$event" BASE_SHA="$base" GITHUB_OUTPUT="$work.out" bash -eo pipefail -c "$step"
  local got_fe got_apps got_infra
  got_fe="$(sed -n 's/^run_fe=//p' "$work.out")"
  got_apps="$(sed -n 's/^fe_apps=//p' "$work.out")"
  got_infra="$(sed -n 's/^run_infra=//p' "$work.out")"
  if [ "$got_fe" = "$run_fe" ] && [ "$got_apps" = "$fe_apps" ] && [ "$got_infra" = "$run_infra" ]; then
    echo "ok $name"
  else
    echo "FAIL $name: run_fe=$got_fe fe_apps=$got_apps run_infra=$got_infra" >&2
    failed=1
  fi
}

all='["employee-web","library-web"]'
check "one app" pull_request true '["employee-web"]' false apps/employee-web/y
check "shared package" pull_request true "$all" false packages/ui/a.vue
check "backend only" pull_request false '[]' false services/employee-service/src/a.rs
check "lockfile only" pull_request true "$all" false bun.lock
check "non-ascii path" pull_request true '["employee-web"]' false apps/employee-web/é.ts
check "quoted name" pull_request true '["employee-web"]' false 'apps/employee-web/say "hi".ts'
check "backslash name" pull_request true '["employee-web"]' false 'apps/employee-web/a\b.ts'
check "line break in name" pull_request false '[]' false $'docs/a\napps/employee-web/b.md'
check "clone check" pull_request true '[]' false scripts/check-clones.py
check "names check" pull_request true '[]' false scripts/check-english-names.py
check "gateway" pull_request false '[]' true infra/gateway/generate.js
check "route map" pull_request true "$all" true packages/vite-config/service-routes.js
check "image files" pull_request false '[]' true services/Dockerfile
check "web server settings" pull_request true '[]' true apps/nginx.conf
check "settings example" pull_request false '[]' true services/employee-service/.env.example
check "service port" pull_request false '[]' true services/employee-service/src/config.rs
check "Rust version" pull_request false '[]' true rust-toolchain.toml
check "database change" pull_request false '[]' true services/employee-service/migrations/0002_x.sql
check "deploy workflow" pull_request false '[]' true .github/workflows/deploy.yml
check "push to dev" push true "$all" true services/employee-service/src/a.rs

git checkout -q -B case "$base"
git mv apps/employee-web/x apps/library-web/moved
git_t commit -qm move
: > "$work.out"
EVENT=pull_request BASE_SHA="$base" GITHUB_OUTPUT="$work.out" bash -eo pipefail -c "$step"
if grep -qxF "fe_apps=$all" "$work.out"; then
  echo "ok moved file"
else
  echo "FAIL moved file: $(cat "$work.out")" >&2
  failed=1
fi

rm -f "$work.out"
exit "$failed"
