#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
commit="$(git rev-parse --verify --quiet "${1:-HEAD}^{commit}")" || {
  echo "unknown commit: ${1:-HEAD}" >&2
  exit 1
}

print_tag() {
  local name="$1" input
  shift
  for input in "$@"; do
    if ! git cat-file -e "$commit:$input" 2>/dev/null; then
      echo "$name needs $input, which is not in $commit" >&2
      exit 1
    fi
  done
  name="${name//-/_}"
  echo "${name^^}_TAG=$(git ls-tree "$commit" -- "$@" | sha256sum | cut -c1-16)"
}

folders() {
  git ls-tree -d --name-only "$commit" -- "$1/"
}

for folder in $(folders services); do
  print_tag "${folder#services/}" Cargo.toml Cargo.lock rust-toolchain.toml crates "$folder" services/Dockerfile .dockerignore
done
for folder in $(folders apps); do
  print_tag "${folder#apps/}" package.json bun.lock bunfig.toml packages "$folder" apps/Dockerfile apps/nginx.conf .dockerignore
done
print_tag gateway infra/gateway infra/hosts.json packages/vite-config
