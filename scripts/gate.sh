#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
export DATABASE_URL="${DATABASE_URL:-postgresql://mts241:mts241@127.0.0.1:5433/postgres}"

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
python3 scripts/test_check_guardrails.py
python3 scripts/check-guardrails.py
python3 scripts/test_check_error_codes.py
python3 scripts/check-error-codes.py
python3 scripts/test_check_clones.py
python3 scripts/check-clones.py

if command -v cargo-nextest >/dev/null 2>&1; then
  cargo nextest run --workspace
else
  cargo test --workspace
fi

cargo run --quiet --package library-service --bin library-emit-openapi -- --check
cargo run --quiet --package counseling-service --bin counseling-emit-openapi -- --check
cargo run --quiet --package correspondence-service --bin correspondence-emit-openapi -- --check
cargo run --quiet --package identity-service --bin identity-emit-openapi -- --check
cargo run --quiet --package student-service --bin student-emit-openapi -- --check
cargo run --quiet --package hr-service --bin hr-emit-openapi -- --check
cargo run --quiet --package academic-service --bin academic-emit-openapi -- --check
cargo run --quiet --package inventory-service --bin inventory-emit-openapi -- --check
cargo run --quiet --package presence-service --bin presence-emit-openapi -- --check
cargo run --quiet --package assessment-service --bin assessment-emit-openapi -- --check
cargo run --quiet --package finance-service --bin finance-emit-openapi -- --check
cargo run --quiet --package admission-service --bin admission-emit-openapi -- --check
cargo run --quiet --package portal-service --bin portal-emit-openapi -- --check
cargo run --quiet --package exam-service --bin exam-emit-openapi -- --check

if command -v cargo-deny >/dev/null 2>&1; then
  cargo deny check
fi

if command -v cargo-machete >/dev/null 2>&1; then
  cargo machete
fi

if [ -f package.json ] && [ "${SKIP_FE:-0}" != "1" ]; then
  bun run fe:validate
fi
