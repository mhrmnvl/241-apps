# Local Development

## Prerequisites

- Rust toolchain pinned by `rust-toolchain.toml` (`rustup` installs `rustfmt` and `clippy`).
- Python 3 (for `scripts/check-guardrails.py`).
- PostgreSQL 16 listening on `127.0.0.1:5433` (shared with `241-apps` local Compose `storage` profile, role `mts241:mts241`).
- Optional faster local tools: `cargo-nextest`, `cargo-deny`, `cargo-machete`, `sccache`, `lld`/`mold`.

## Running checks and tests

```bash
export DATABASE_URL="postgresql://mts241:mts241@127.0.0.1:5433/postgres"
bash scripts/gate.sh
```

## Running `library-service` locally

```bash
cp services/library-service/.env.example services/library-service/.env
set -a && source services/library-service/.env && set +a
cargo run -p library-service --bin library-service -- --migrate
cargo run -p library-service --bin library-service
```

## Syncing OpenAPI to sibling `241-apps` checkout

```bash
bash scripts/sync-contract.sh ~/projects/241-apps
```
