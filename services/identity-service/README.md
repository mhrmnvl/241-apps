# identity-service

## Purpose

Central authentication, SSO PKCE, RBAC catalog, profiles, Kemendagri regions, school unit metadata, audit log ingestion, and account provisioning service for MTs Persis 241 Al-Ikhlash (73 paths / 107 operations).

Port `3000` locally; database `identity` (21 tables).

## Depends on

- Workspace crate: `platform-core`.
- PostgreSQL 16 (its own `identity` database).
- Optional external integrations: Google OAuth (`GOOGLE_*`), Resend email (`RESEND_*`), S3-compatible object storage (`S3_*`, fail-closed 503 for avatar upload when unconfigured).

## Rules specific to this package

- Password hashes use Argon2id (`m=19456`, `t=2`, `p=1`) guarded by `PASSWORD_HASH_CONCURRENCY` semaphore; legacy bcrypt hashes are transparently upgraded to Argon2id on login.
- RBAC catalog (`catalog/permissions.json`, `catalog/default_roles.json`, `catalog/module_apps.json`) is loaded as embedded data so zero role literals or `.roles` branches exist in Rust code.
- Break-glass role (`SUPER_ADMIN`) isolation applies to role CRUD/assignment and user modification/deletion.
- Batch password reset (`POST /accounts/passwords/reset`) runs under a dedicated 120s timeout sub-router; profile JSON routes enforce 1 MiB body limit while avatar upload allows 6 MiB.

## Gotchas

- Run `identity-service --migrate` before starting on a fresh database (runs SQL migrations + idempotent permission/role catalog sync).
- Additional CLI flags: `--seed-admin` (requires `SEED_ADMIN_PASSWORD >= 12`), `--seed-regions` (imports `data/regions.tsv`), and `--healthcheck` (used by `distroless/cc` container health checks).
- Regenerate `contracts/identity/openapi.json` via `cargo run -p identity-service --bin identity-emit-openapi -- --write contracts/identity/openapi.json` after any DTO or route change.

## Open work

- Production VPS registration (`services.json`, `compose.yaml`, `lock.json`) is deferred until full cutover.
