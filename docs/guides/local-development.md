# Local Development

## Prerequisites

- Rust toolchain pinned by `rust-toolchain.toml` (`rustup` installs `rustfmt` and `clippy`).
- Python 3 (for `scripts/check-guardrails.py`).
- PostgreSQL 16 listening on `127.0.0.1:5433` (shared with `241-apps` local Compose `storage` profile, role `mts241:mts241`).
- Optional faster local tools: `cargo-nextest`, `cargo-deny`, `cargo-machete`, `sccache`, `lld`/`mold`.

## Dependency updates

Dependabot checks Cargo, the Rust toolchain, Bun, Dockerfiles and GitHub Actions on Mondays at 07:00 Asia/Jakarta. Validation and release use the Rust version and components in `rust-toolchain.toml`. The workspace `rust-version` sets the minimum supported compiler separately.

Repository maintainers must enable auto-merge and squash merging and require `ci-ok` on the default branch. After validation, only same-repository Dependabot pull requests to that branch with minor or patch updates qualify for auto-merge. Changes to workflows, `infra/` or `deny.toml` require manual review. Check the Dependabot update logs for skipped dependencies and review runtime versions in workflow inputs separately.

Bun catalog entries use a separate Monday 07:00 Asia/Jakarta workflow. It respects the TypeScript range in the catalog and checks other entries for the latest versions, including major releases. It opens one pull request for manual review. An open catalog pull request pauses new proposals. Close or merge it before rerunning the workflow on the default branch.

Install the repository GitHub App with Contents and Pull requests write access. Configure `BOT_APP_ID` as a variable and `BOT_APP_PRIVATE_KEY` as a secret. The workflow uses the existing MIT-licensed `actions/create-github-app-token` action with a repository-scoped token so the pull request triggers validation. Dependency resolution runs before token creation with lifecycle scripts disabled. Disable the Bun catalog workflow to pause updates.

If a toolchain update breaks the build, revert the toolchain change and rerun validation before releasing.

## Running checks and tests

```bash
export DATABASE_URL="postgresql://mts241:mts241@127.0.0.1:5433/postgres"
bash scripts/gate.sh
```

## Local service secrets

Generate credentials with `openssl rand -hex 32`. Supply one shared `PROVISIONING_SERVICE_TOKEN` to identity and each local service, and generate an independent `JWT_SECRET` for identity. There are no defaults. Keep both values out of tracked files, shell history, and logs. Use the process environment or a local secret store.

## Session lifetime

Identity defaults to 60 minutes of idle time (`JWT_REFRESH_EXPIRATION`) and 24 hours of absolute lifetime (`SESSION_ABSOLUTE_TTL`, allowed from `1h` to `30d`). With the default 15-minute access token, a browser session can expire after roughly 45–60 minutes of inactivity because it only refreshes after a 401. A successful refresh never extends the session beyond its absolute expiry or keeps an SSO child alive after its parent expires.

## Running `library-service` locally

```bash
cp services/library-service/.env.example services/library-service/.env
set -a && source services/library-service/.env && set +a
read -r -s -p "Local provisioning token: " PROVISIONING_SERVICE_TOKEN
export PROVISIONING_SERVICE_TOKEN
cargo run -p library-service --bin library-service -- --migrate
cargo run -p library-service --bin library-service
```

## Syncing OpenAPI to sibling `241-apps` checkout

```bash
bash scripts/sync-contract.sh ~/projects/241-apps
```
