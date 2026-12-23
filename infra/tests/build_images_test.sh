#!/usr/bin/env bash
set -euo pipefail

scripts="$(cd "$(dirname "${BASH_SOURCE[0]}")/../scripts" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fail() {
  echo "FAIL: $1" >&2
  cat "$tmp/output" >&2
  exit 1
}

mkdir -p "$tmp/repo/infra/scripts" "$tmp/bin"
cp "$scripts/build-images.sh" "$tmp/repo/infra/scripts/"
printf '#!/usr/bin/env bash\necho GATEWAY_TAG=0123456789abcdef\n' >"$tmp/repo/infra/scripts/image-tags.sh"
cat >"$tmp/bin/docker" <<'SH'
#!/usr/bin/env bash
echo "$*" >>"$CALLS"
if [[ "$1" == push ]] && (($(grep -c '^push ' "$CALLS") <= REFUSED_PUSHES)); then
  echo "unknown blob" >&2
  exit 1
fi
SH
printf '#!/usr/bin/env bash\n' | tee "$tmp/bin/git" >"$tmp/bin/sleep"
chmod +x "$tmp"/bin/* "$tmp/repo/infra/scripts/"*

build() {
  : >"$tmp/calls"
  CALLS="$tmp/calls" REFUSED_PUSHES="$1" PATH="$tmp/bin:$PATH" \
    "$tmp/repo/infra/scripts/build-images.sh" --push gateway >"$tmp/output" 2>&1
}

pushes() {
  grep -c '^push ' "$tmp/calls"
}

build 0 || fail "a normal push"
[[ "$(pushes)" == 1 ]] || fail "a normal push runs once"
build 2 || fail "a push that the registry refuses twice"
[[ "$(pushes)" == 3 ]] || fail "expected 3 pushes, got $(pushes)"
if build 9; then
  fail "a push that always fails must stop the build"
fi
[[ "$(pushes)" == 3 ]] || fail "expected to give up after 3 pushes, got $(pushes)"

echo PASS
