# 0001: Cargo Workspace and `service-kit`

## Context

`241-apps` runs 11 NestJS services (~1.1 GB idle RAM, ~10.84 GB Docker images across 24 images) on a shared `1 vCPU / 4 GB` VPS. Adding new services and gradually migrating existing services to Rust keeps per-service idle RAM around 10-20 MiB and container images around 25-35 MB.

## Decision

Keep all Rust microservices in a dedicated pure-Rust Cargo workspace (`~/projects/rust/241-apps`, planned public GitHub repo `mts241alikhlash/241-services`) with zero Node.js/pnpm coupling. Shared cross-cutting infrastructure lives once in `crates/service-kit` (named `platform-core` until 26 December 2026; mirroring `@mts241alikhlash/nest-core` wire contracts for identity introspection, single `SUPER_ADMIN` bypass, provisioning tokens, audit logging, response/error envelopes, health checks, DB pooling, and `Asia/Jakarta` time).

## Consequences

- Every future migrated Rust service reuses `service-kit` and inherits workspace lints and guardrails immediately.
- Default runtime stays `TOKIO_WORKER_THREADS=1` with `min_connections=0, max_connections=5` for single-core VPS headroom.
- Cross-repo integration with `241-apps` happens strictly through published GHCR images, emitted OpenAPI JSON contracts, and HTTP calls.
