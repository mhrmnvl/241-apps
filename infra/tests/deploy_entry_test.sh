#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.test GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.test
export DEPLOY_ROOT="$tmp/code"
origin="$tmp/origin"

commit() {
  git -C "$origin" add .
  git -C "$origin" commit -q --allow-empty -m "$1"
  git -C "$origin" rev-parse HEAD
}

deploy() {
  SSH_ORIGINAL_COMMAND="$1" bash infra/scripts/deploy-entry.sh >"$tmp/out" 2>&1
}

refused() {
  if deploy "$1"; then fail "'$1' was accepted"; fi
  [[ ! -e "$tmp/calls" ]] || fail "'$1' reached deploy.sh"
  grep -q "$2" "$tmp/out" || fail "'$1' gave another message: $(<"$tmp/out")"
}

git init -q -b main "$origin"
mkdir -p "$origin/infra/scripts"
cat >"$origin/infra/scripts/deploy.sh" <<'STUB'
#!/usr/bin/env bash
echo "start $(git rev-parse HEAD)" >>"$DEPLOY_ROOT/../calls"
echo "first line"
sleep 0.5
echo "second line"
echo "third line"
echo "end $(git rev-parse HEAD)" >>"$DEPLOY_ROOT/../calls"
[[ ! -e "$DEPLOY_ROOT/../broken" ]] || exit 3
STUB
chmod +x "$origin/infra/scripts/deploy.sh"
old_system="$(commit "old system")"
touch "$origin/infra/scripts/image-tags.sh"
one="$(commit one)"
git clone -q "$origin" "$DEPLOY_ROOT"
two="$(commit two)"
git -C "$origin" switch -q -c side
side="$(commit side)"
git -C "$origin" switch -q main

for command in "" "deploy $two" "$two extra"; do
  refused "$command" "usage"
done
for command in "${two:0:7}" "${two^^}" ";id" "\$(id)" "main"; do
  refused "$command" "invalid commit"
done
refused "$side" "not on origin/main"
refused "$(printf '0%.0s' {1..40})" "not on origin/main"
refused "$old_system" "old system"
echo "echo changed" >>"$DEPLOY_ROOT/infra/scripts/deploy.sh"
refused "$two" "changed files"
git -C "$DEPLOY_ROOT" checkout -q -- .

deploy "$two" || fail "a good commit was refused: $(<"$tmp/out")"
expect "deployed commit" "$(<"$tmp/calls")" "start $two"$'\n'"end $two"

grep -q "third line" "$tmp/out" || fail "the output of the deploy is missing"

touch "$tmp/broken"
code=0
deploy "$two" || code=$?
expect "code of a failing deploy" "$code" 3
rm "$tmp/broken" "$tmp/calls"

SSH_ORIGINAL_COMMAND="$two" bash infra/scripts/deploy-entry.sh 2>&1 | head -1 >"$tmp/out" || true
expect "what a lost reader saw" "$(<"$tmp/out")" "first line"
wait_for grep -q "^end" "$tmp/calls" || fail "a lost connection stopped the deploy"

rm "$tmp/calls"
SSH_ORIGINAL_COMMAND="$one" bash infra/scripts/deploy-entry.sh &
SSH_ORIGINAL_COMMAND="$two" bash infra/scripts/deploy-entry.sh &
wait
expect "two deploys at once" "$(awk '{ print $1 }' "$tmp/calls" | paste -sd' ')" "start end start end"
expect "both ran" "$(sort -u "$tmp/calls" | wc -l)" 4

rm "$tmp/calls"
git -C "$origin" switch -q -c dev
three="$(commit three)"
git -C "$origin" switch -q main
git -C "$origin" branch -q -m main gone
refused "$three" "not on origin/main"
export DEPLOY_ROOT="$tmp/241-apps-dev"
git clone -q --branch dev "$origin" "$DEPLOY_ROOT"
deploy "$three" || fail "the dev site refused a commit of dev: $(<"$tmp/out")"
expect "commit on the dev site" "$(<"$tmp/calls")" "start $three"$'\n'"end $three"
rm "$tmp/calls"
refused "$side" "not on origin/dev"

echo PASS
