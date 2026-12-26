# Local Development

## Prerequisites

- Rust toolchain pinned by `rust-toolchain.toml` (`rustup` installs `rustfmt` and `clippy`).
- Python 3 (for `scripts/check-guardrails.py`).
- PostgreSQL 16 on `127.0.0.1:5433` with the role `mts241` and the password `mts241`: `docker run -d --name 241-apps-postgres-1 -p 127.0.0.1:5433:5432 -e POSTGRES_USER=mts241 -e POSTGRES_PASSWORD=mts241 postgres:16-alpine`.
- Optional faster local tools: `cargo-nextest`, `cargo-deny`, `cargo-machete`, `sccache`, `lld`/`mold`.

## Dependency updates

Dependabot checks Cargo, Bun, Dockerfiles and GitHub Actions on Mondays at 07:00 Asia/Jakarta. Validation and release use the Rust version and components in `rust-toolchain.toml`. The workspace `rust-version` sets the minimum supported compiler separately.

Repository maintainers must allow squash merging. The merge job of Dependabot runs after `ci-ok`, so it needs no auto-merge setting. After validation, only same-repository Dependabot pull requests to that branch with minor or patch updates qualify for auto-merge. Changes to workflows, `infra/` or `deny.toml` require manual review. Check the Dependabot update logs for skipped dependencies and review runtime versions in workflow inputs separately.

Dependabot updates the Bun workspace catalog in `package.json` and the corresponding `bun.lock` entries. The Bun rule in `.github/dependabot.yml` excludes TypeScript major version updates. Plan those upgrades separately. Bun itself has one version, `packageManager` in `package.json`, and the image in `apps/Dockerfile` must be the same. Dependabot cannot change both, so its Docker rule skips `oven/bun`: change the two by hand in one pull request, then run `bun upgrade` on each laptop.

Rust works the same way: `channel` in `rust-toolchain.toml` and the `cargo-chef` image in `services/Dockerfile` have one version and change together. The image appears some days after a new Rust, so the pull request that Dependabot opens for the image is the sign to change both. `infra/tests/consistency.test.js` fails when they differ.

If a toolchain update breaks the build, revert the toolchain change and rerun validation before releasing.

## Running checks and tests

Rust tests need `export DATABASE_URL="postgresql://mts241:mts241@127.0.0.1:5433/postgres"`. Which checks run on your computer and which on GitHub: [full gate](../standards/testing.md#full-gate).

`bun run fe:apps` validates every web app, two at a time. Set `FE_APPS_CONCURRENCY` to change the limit. `bun run fe:apps --changed` validates only the apps affected since the merge base with `dev`, including uncommitted and untracked files. A change to shared packages, contracts or root tooling selects every app.

## Start an app with everything it needs

```bash
bun run dev library
bun run dev academic assessment
```

The command starts the named web apps, the account app for signing in, and every service that they call. It creates missing databases on this computer (`<name>_dev`), brings them up to date, adds the user `admin`, and stops everything with Ctrl+C or when one program stops.

- The settings of a service come from its `.env.example`. A value in an untracked `.env` beside it wins.
- The first start writes `JWT_SECRET`, `PROVISIONING_SERVICE_TOKEN` and `SEED_ADMIN_PASSWORD` to the untracked file `.env.dev`. Sign in as `admin` with the last one. If the database already had an `admin`, start once with `SEED_ADMIN_RESET=true` in `services/identity-service/.env`, then remove the line.
- The school is empty at first: add an academic year in the academic app, then the rest.
- Pictures and files need an S3 server on `127.0.0.1:9000`. The rest works without it.
- The address lists stay empty until this has run once: `DATABASE_URL=postgresql://mts241:mts241@127.0.0.1:5433/identity_dev cargo run -p identity-service --bin identity-service -- --seed-regions services/identity-service/data/regions.tsv`.

## Session lifetime

Identity defaults to 60 minutes of idle time (`JWT_REFRESH_EXPIRATION`) and 24 hours of absolute lifetime (`SESSION_ABSOLUTE_TTL`, allowed from `1h` to `30d`). With the default 15-minute access token, a browser session can expire after roughly 45–60 minutes of inactivity because it only refreshes after a 401. A successful refresh never extends the session beyond its absolute expiry or keeps an SSO child alive after its parent expires.

## Commands of every service

```bash
cargo run -p <service> --bin <service> -- --migrate
cargo run -p <service> --bin <service>
cargo run -p <service> --bin <name>-emit-openapi -- --write contracts/<name>/openapi.json
bun run api:generate
```

Run the first one on an empty database and after a new migration, the last two after a change to a DTO or a route. The images have no shell or `curl`; the container asks `<service> --healthcheck`. Seeds with example data refuse to run in production.

## Web apps

`bun run --filter <app> dev` starts one web app alone. It finds the services on their local ports from `packages/vite-config/service-routes.js`. To use a service at another address, set `<NAME>_SERVICE_URL`, for example `ACADEMIC_SERVICE_URL`, in the shell or in an untracked `.env` of the app. `VITE_API_BASE_URL` stays empty: the browser asks its own address.
