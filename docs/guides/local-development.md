# Local Development

## Prerequisites

- Rust toolchain pinned by `rust-toolchain.toml` (`rustup` installs `rustfmt` and `clippy`).
- Python 3 (for `scripts/check-guardrails.py`).
- PostgreSQL 16 listening on `127.0.0.1:5433` (shared with `241-apps` local Compose `storage` profile, role `mts241:mts241`).
- Optional faster local tools: `cargo-nextest`, `cargo-deny`, `cargo-machete`, `sccache`, `lld`/`mold`.

## Dependency updates

Dependabot checks Cargo, the Rust toolchain, Bun, Dockerfiles and GitHub Actions on Mondays at 07:00 Asia/Jakarta. Validation and release use the Rust version and components in `rust-toolchain.toml`. The workspace `rust-version` sets the minimum supported compiler separately.

Repository maintainers must enable auto-merge and squash merging and require `ci-ok` on the default branch. After validation, only same-repository Dependabot pull requests to that branch with minor or patch updates qualify for auto-merge. Changes to workflows, `infra/` or `deny.toml` require manual review. Check the Dependabot update logs for skipped dependencies and review runtime versions in workflow inputs separately.

Dependabot updates the Bun workspace catalog in `package.json` and the corresponding `bun.lock` entries. The Bun rule in `.github/dependabot.yml` excludes TypeScript major version updates. Plan those upgrades separately.

If a toolchain update breaks the build, revert the toolchain change and rerun validation before releasing.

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
