#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_REPO="${1:-$HOME/projects/241-apps}"

cargo run --quiet --manifest-path "$ROOT/Cargo.toml" --package library-service --bin library-emit-openapi -- --write "$ROOT/contracts/library/openapi.json"
mkdir -p "$TARGET_REPO/contracts/library"
cp "$ROOT/contracts/library/openapi.json" "$TARGET_REPO/contracts/library/openapi.json"
echo "Synced contracts/library/openapi.json -> $TARGET_REPO/contracts/library/openapi.json"
