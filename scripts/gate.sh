#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
export DATABASE_URL="${DATABASE_URL:-postgresql://mts241:mts241@127.0.0.1:5433/postgres}"

lint() {
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets -- -D warnings
  python3 scripts/test_check_guardrails.py
  python3 scripts/check-guardrails.py
  python3 scripts/test_check_service_graph.py
  python3 scripts/check-service-graph.py
  python3 scripts/test_check_permissions.py
  python3 scripts/check-permissions.py
  python3 scripts/test_check_api_shape.py
  python3 scripts/check-api-shape.py
  python3 scripts/test_check_error_codes.py
  python3 scripts/check-error-codes.py
  python3 scripts/test_check_clones.py
  python3 scripts/check-clones.py
  python3 scripts/test_check_english_names.py
  python3 scripts/check-english-names.py
  python3 scripts/test_check_wording.py
  python3 scripts/check-wording.py
  if command -v cargo-deny >/dev/null 2>&1; then
    cargo deny check
  fi
  if command -v cargo-machete >/dev/null 2>&1; then
    cargo machete
  fi
}

tests() {
  python3 scripts/test_check_sql.py
  python3 scripts/check-sql.py
  if command -v cargo-nextest >/dev/null 2>&1; then
    cargo nextest run --workspace --no-fail-fast
  else
    cargo test --workspace
  fi
}

contracts() {
  local folder name names=() bins=()
  for folder in services/*-service/; do
    name="$(basename "$folder" -service)"
    names+=("$name")
    bins+=(--bin "$name-emit-openapi")
  done
  cargo build --workspace "${bins[@]}"
  for name in "${names[@]}"; do
    "${CARGO_TARGET_DIR:-target}/debug/$name-emit-openapi" --check
  done
}

if (($# == 0)); then
  set -- lint test contracts web
fi
for stage in "$@"; do
  case "$stage" in
    lint) lint ;;
    test) tests ;;
    contracts) contracts ;;
    web) bun run fe:validate ;;
    *)
      echo "unknown stage: $stage; use lint, test, contracts or web" >&2
      exit 2
      ;;
  esac
done
