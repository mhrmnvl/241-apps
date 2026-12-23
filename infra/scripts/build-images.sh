#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
prefix="${IMAGE_PREFIX:-ghcr.io/mts241alikhlash}"
push=false
if [[ "${1:-}" == --push ]]; then
  push=true
  shift
fi
if [[ $# -eq 0 ]]; then
  echo "usage: build-images.sh [--push] <image>..." >&2
  exit 2
fi

packages=()
for name in "$@"; do
  if [[ "$name" == *-service ]]; then
    packages+=("$name")
  fi
done

for name in "$@"; do
  image="$prefix/$name:local"
  case "$name" in
    *-service) options=(-f services/Dockerfile --build-arg "PACKAGES=${packages[*]}" --build-arg "SERVICE=$name") ;;
    *-web) options=(-f apps/Dockerfile --build-arg "APP=$name") ;;
    gateway) options=(-f infra/gateway/Dockerfile) ;;
    *)
      echo "unknown image: $name" >&2
      exit 2
      ;;
  esac
  echo "==> build $image"
  docker build "${options[@]}" -t "$image" .
  if $push; then
    docker push "$image"
  fi
done
