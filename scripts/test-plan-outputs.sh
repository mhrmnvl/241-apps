#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

step="$(bun -e 'const f = Bun.YAML.parse(await Bun.file(process.argv[1]).text()); process.stdout.write(f.jobs.plan.steps.find((s) => s.id === "plan").run)' "$root/.github/workflows/validate.yml")"

git_t() {
  git -c user.name=t -c user.email=t@t.invalid "$@"
}

mkdir -p "$work/scripts" "$work/apps/hr-web" "$work/apps/library-web"
cp "$root/scripts/affected-apps.mjs" "$work/scripts/"
touch "$work/apps/hr-web/x" "$work/apps/library-web/x"
touch "$work/apps/hr-web/package.json" "$work/apps/library-web/package.json"
cd "$work"
git init -q -b main
git add -A
git_t commit -qm base
base="$(git rev-parse HEAD)"

failed=0

check() {
  local name="$1" event="$2" run_fe="$3" fe_apps="$4" file
  shift 4
  git checkout -q -B case "$base"
  for file in "$@"; do
    mkdir -p "$(dirname "$file")"
    echo changed > "$file"
  done
  git add -A
  git_t commit -qm change --allow-empty
  : > "$work.out"
  EVENT="$event" BASE_SHA="$base" GITHUB_OUTPUT="$work.out" bash -eo pipefail -c "$step"
  local got_fe got_apps
  got_fe="$(sed -n 's/^run_fe=//p' "$work.out")"
  got_apps="$(sed -n 's/^fe_apps=//p' "$work.out")"
  if [ "$got_fe" = "$run_fe" ] && [ "$got_apps" = "$fe_apps" ]; then
    echo "ok $name"
  else
    echo "FAIL $name: run_fe=$got_fe fe_apps=$got_apps" >&2
    failed=1
  fi
}

all='["hr-web","library-web"]'
check "one app" pull_request true '["hr-web"]' apps/hr-web/y
check "shared package" pull_request true "$all" packages/ui/a.vue
check "backend only" pull_request false '[]' services/hr-service/src/a.rs
check "lockfile only" pull_request true "$all" bun.lock
check "non-ascii path" pull_request true '["hr-web"]' apps/hr-web/é.ts
check "quoted name" pull_request true '["hr-web"]' 'apps/hr-web/say "hi".ts'
check "backslash name" pull_request true '["hr-web"]' 'apps/hr-web/a\b.ts'
check "line break in name" pull_request false '[]' $'docs/a\napps/hr-web/b.md'
check "clone check" pull_request true '[]' scripts/check-clones.py
check "push to main" push true "$all" services/hr-service/src/a.rs

git checkout -q -B case "$base"
git mv apps/hr-web/x apps/library-web/moved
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
