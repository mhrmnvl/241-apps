# 0002: Cross-Repo Contract and Release Sync

Replaced by [0003](0003-one-repository-deploy-by-commit.md).

## Context

Web apps (`packages/*-api`), `identity-service`, the nginx gateway, and `infra/deployment/lock.json` live in `mts241alikhlash/241-apps`, while Rust services live in this pure-Rust repository.

## Decision

Use code-first OpenAPI emission (`utoipa` + `emit-openapi` binary) to commit deterministic `contracts/<service>/openapi.json` files whose `info.version` matches `Cargo.toml`. Manage SemVer releases via `release-plz` (`publish = false`, Conventional Commits -> Release PR -> tag). On service tag release, GitHub Actions builds and pushes a public `gcr.io/distroless/cc-debian12` GHCR image (SBOM + provenance) and dispatches `repository_dispatch` (`rust-service-released`) to `mts241alikhlash/241-apps` using `BOT_APP_ID`. `241-apps` opens an automated sync PR updating `contracts/<service>/openapi.json`, regenerating `packages/<service>-api`, and pinning `lock.json` once the service is registered in `infra/upstreams/services.json` (deferred until `library-web` ships for v1).

## Consequences

- `packages/library-api` is versioned solely by `release-plz` (ignored by Changesets in `241-apps` to prevent double bumps).
- Public repository and public GHCR packages preserve anonymous VPS `docker compose pull` without new server credentials.
- All merges affecting `lock.json` and VPS deploys stay gated behind owner approval.
