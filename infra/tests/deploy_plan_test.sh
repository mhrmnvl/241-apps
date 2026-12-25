#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.test GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.test
export IMAGE_PREFIX=registry.test/school RUNNER_TEMP="$tmp" GITHUB_OUTPUT="$tmp/output" GITHUB_STEP_SUMMARY="$tmp/summary"
export PRESENT="$tmp/present"
step="$(bun -e 'const flow = Bun.YAML.parse(await Bun.file(process.argv[1]).text()); process.stdout.write(flow.jobs.plan.steps.find((step) => step.id === "plan").run)' "$root/.github/workflows/deploy.yml")"
passed="$(bun -e 'const flow = Bun.YAML.parse(await Bun.file(process.argv[1]).text()); process.stdout.write(flow.jobs.plan.steps.find((step) => step.id === "passed").run)' "$root/.github/workflows/deploy.yml")"
real_path="$PATH"

plan() {
  : >"$GITHUB_OUTPUT"
  (cd "$tmp/clone" && REF="$1" RELEASE_BRANCH="${2:-main}" PATH="$tmp/bin:$real_path" bash -eo pipefail -c "$step") >"$tmp/out" 2>&1
}

output() {
  sed -n "s/^$1=//p" "$GITHUB_OUTPUT"
}

mkdir "$tmp/bin"
cat >"$tmp/bin/docker" <<'STUB'
#!/usr/bin/env bash
[[ "$1 $2" == "manifest inspect" ]] && grep -qxF "$3" "$PRESENT"
STUB
cat >"$tmp/bin/gh" <<'STUB'
#!/usr/bin/env bash
echo "$*" >"$ASKED"
[[ "$ANSWER" != unreachable ]] || exit 1
echo "$ANSWER"
STUB
chmod +x "$tmp/bin/docker" "$tmp/bin/gh"
export ASKED="$tmp/asked" WORK_REPOSITORY=mhrmnvl/241-apps

for answer in 0 "" null unreachable; do
  if COMMIT=abc ANSWER="$answer" PATH="$tmp/bin:$real_path" bash -eo pipefail -c "$passed" >/dev/null 2>&1; then
    fail "a commit was accepted although GitHub answered '$answer'"
  fi
done
COMMIT=abc ANSWER=1 PATH="$tmp/bin:$real_path" bash -eo pipefail -c "$passed" >/dev/null || fail "a commit that passed was refused"
for part in repos/mhrmnvl/241-apps/actions/workflows/validate.yml/runs head_sha=abc event=push status=success; do
  grep -qF -- "$part" "$ASKED" || fail "GitHub was not asked for $part"
done

git init -q -b main "$tmp/origin"
git ls-files -z --cached --others --exclude-standard infra packages/vite-config Cargo.toml Cargo.lock rust-toolchain.toml 'crates/*/Cargo.toml' \
  services/Dockerfile 'services/*/.env.example' package.json bun.lock bunfig.toml .dockerignore apps/Dockerfile apps/nginx.conf 'apps/*/package.json' |
  tar -c --null -T - | tar -x -C "$tmp/origin"
git -C "$tmp/origin" add -A
git -C "$tmp/origin" commit -q -m one
git -C "$tmp/origin" tag deploy-2026-12-22-abcdef0
one="$(git -C "$tmp/origin" rev-parse HEAD)"
echo change >>"$tmp/origin/services/employee-service/.env.example"
git -C "$tmp/origin" commit -q -am two
two="$(git -C "$tmp/origin" rev-parse HEAD)"
git -C "$tmp/origin" switch -q -c side
git -C "$tmp/origin" commit -q --allow-empty -m side
git -C "$tmp/origin" switch -q main
git clone -q "$tmp/origin" "$tmp/clone"

for ref in side nothing "$(git -C "$tmp/origin" rev-parse side)"; do
  if plan "$ref"; then fail "$ref was accepted"; fi
  expect "output for $ref" "$(<"$GITHUB_OUTPUT")" ""
done

if plan side main; then fail "side was accepted on main"; fi
plan "" side || fail "the newest commit of the release branch was refused: $(<"$tmp/out")"
expect "newest commit of the branch" "$(output commit)" "$(git -C "$tmp/origin" rev-parse side)"

: >"$PRESENT"
plan main || fail "plan failed: $(<"$tmp/out")"
expect "commit" "$(output commit)" "$two"
wanted() {
  sed -nE "s/^ +image: .*\/([a-z-]+$1):.*/\1/p" infra/compose/compose.yaml | sort
}
expect "missing services" "$(output services | tr ' ' '\n' | sort)" "$(wanted -service)"
expect "missing apps" "$(output images | jq -r '.[]' | sort)" "$( (wanted -web && echo gateway) | sort)"

(cd "$tmp/clone" && infra/scripts/image-tags.sh "$one") | while IFS='=' read -r name tag; do
  name="${name%_TAG}"
  name="${name,,}"
  echo "$IMAGE_PREFIX/${name//_/-}:$tag"
done >"$PRESENT"
plan main || fail "plan failed: $(<"$tmp/out")"
expect "only the changed service" "$(output services)" employee-service
expect "no other image" "$(output images)" "[]"
for ref in deploy-2026-12-22-abcdef0 "$one"; do
  plan "$ref" || fail "plan failed for $ref: $(<"$tmp/out")"
  expect "commit of $ref" "$(output commit)" "$one"
  expect "nothing to build for $ref" "$(output services)$(output images)" "[]"
done

echo PASS
