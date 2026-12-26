# 241 Apps (Rust + Bun)

Next-generation monorepo for MTs Persis 241 Al-Ikhlash: Rust microservices and Bun-managed Vue 3 + Vite 8 web apps, migrating progressively from the legacy NestJS/pnpm monorepo.

## Layout

| Folder       | Holds                                                                                         |
| ------------ | --------------------------------------------------------------------------------------------- |
| `crates/`    | Shared Rust crates (`service-kit`)                                                            |
| `services/`  | Independent Rust HTTP microservices (`library-service`, one PostgreSQL database each)         |
| `contracts/` | Deterministic OpenAPI contracts emitted from services (`emit-openapi`)                        |
| `packages/`  | Shared FE packages (`ui`, `web-shared`, `platform`, `*-config`) and generated `*-api` clients |
| `apps/`      | Vue 3 + Vite 8 web apps (`library-web`, ...)                                                  |
| `infra/`     | Compose file, gateway, host site, deploy, backup and monitoring files of the server           |
| `docs/`      | Standards, architecture decision records, guides, and design specs                            |
| `scripts/`   | Guardrail checks, API client generator, and unified verification gate                         |

## Quickstart

```bash
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
bun install
bun run api:generate
```

The checks and the [full gate](docs/standards/testing.md#full-gate) are described in the testing standard.

See [local development](docs/guides/local-development.md) for running services and web apps locally.

## Documentation

- Standards: [backend](docs/standards/backend.md), [api](docs/standards/api.md), [security](docs/standards/security.md), [testing](docs/standards/testing.md)
- Guides: [local development](docs/guides/local-development.md), [add a service](docs/guides/add-service.md), [deploy](docs/guides/deploy.md), [server](docs/guides/server.md), [backup and restore](docs/guides/backup-restore.md), [logging](docs/guides/logging.md), [monitoring](docs/guides/monitoring.md)
- Decisions: [ADR 0001](docs/adr/0001-cargo-workspace-and-service-kit.md), [ADR 0002](docs/adr/0002-cross-repo-contract-and-release-sync.md) (replaced), [ADR 0003](docs/adr/0003-one-repository-deploy-by-commit.md)
- Glossary: [GLOSSARY.md](GLOSSARY.md)
