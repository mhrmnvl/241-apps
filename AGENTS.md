# AGENTS.md

This repository holds the next-generation monorepo for MTs Persis 241 Al-Ikhlash: Rust microservices (`services/*`) on shared crates (`crates/*`), deterministic OpenAPI contracts (`contracts/*`), and Bun-managed Vue 3 + Vite 8 web apps (`packages/*`, `apps/*`).

## Before you edit

Read the `README.md` of the app, service or crate: it holds only what is special there. Everything that counts for all of them is on this page, in the standards below, or in a check. A new general rule goes there too, never into one package.

- [backend](docs/standards/backend.md)
- Before changing web apps or shared web packages, read [frontend](docs/standards/frontend.md) for ownership, data flow, performance and verification.
- For screens, forms, dialogs, tables or print output, also read [UI](docs/standards/ui.md).
- [api](docs/standards/api.md)
- [security](docs/standards/security.md)
- [testing](docs/standards/testing.md)
- For changes to rendering, data volume, queries, caches, network traffic, concurrency or runtime limits, apply [performance](docs/standards/performance.md).
- For jobs, migrations, telemetry, deployments, CI or recovery, apply [operations](docs/standards/operations.md).
- [GLOSSARY.md](GLOSSARY.md)

## Non-negotiable working rules

### Rust (`crates/**`, `services/**`)

- **Zero comments in Rust source:** no `//`, `/* */`, or `///` in `crates/**/*.rs` or `services/**/*.rs`. This overrides external skill defaults (such as `BeautifulRust` rustdoc recommendations). Use `#[expect(lint_name, reason = "...")]` for lint exceptions and `utoipa` attributes without doc comments.
- **File size budget:** every production `.rs` file (`**/src/**/*.rs`, excluding `#[cfg(test)]`) must stay at or below 200 non-empty lines. Split by domain responsibility or one operation per file, never artificial `helpers_1.rs` splits.
- **Strict workspace lints:** `unsafe_code = "forbid"`, `unwrap_used = "deny"`, `expect_used = "deny"`, `panic = "deny"`, `todo = "deny"`, `unimplemented = "deny"`, `too_many_lines = "deny"` (50), `cognitive_complexity = "deny"` (15).
- **US English only:** source text in `crates/**` and `services/**` is US English, including error messages, response messages and log lines. A refusal carries a stable `SCREAMING_SNAKE_CASE` code; the web shows the Indonesian sentence for that code. Indonesian stays only where it is data or a document people receive: RDM and EMIS fields, Excel headers, printed documents, emails, seeds and database values.
- **Single role bypass:** `"SUPER_ADMIN"` is checked ONLY in `crates/platform-core/src/access_control.rs`. Never compare role codes in services.
- **VPS constraints:** default `TOKIO_WORKER_THREADS=1`, DB pool `min_connections=0`, `max_connections=5`, `rustls` only, no `features = ["full"]`. Never compile Rust on the production VPS.

### Frontend (`apps/**`, `packages/**`)

- **Package manager & runtime:** Bun (`bunfig.toml` with `linker = "isolated"`, shared versions in root `package.json` `workspaces.catalog`). Build & test stay on Vite 8 (Rolldown), Vitest, and `vue-tsc`.
- **Zero legacy bloat:** all HTTP uses native `fetch` / `openapi-fetch` (`createServiceClient`), forms use the internal Standard Schema / Zod engine in `@mts241alikhlash/ui/form` (`useForm`, `FloatingField`), UI labels are Indonesian directly, and `cn` has a single source of truth in `@mts241alikhlash/web-shared/utils/utils`. Do not add `axios`, `vee-validate`, `vue-i18n`, `date-fns`, `shiki`, `@unovis/vue`, or `embla-carousel-vue`.
- **State management:** server state in `@tanstack/vue-query`, global auth/profile state in Pinia (`packages/platform`), page filters/pagination/tabs in URL query (`useQueryState`), and ephemeral modal/UI state in local `ref()`.
- **Shared code through its package:** import `@mts241alikhlash/{ui,platform,web-shared}/...`, never a file path into another package. Ports, services and address prefixes of the apps are in `packages/vite-config/service-routes.js`; after a change run `bun infra/gateway/generate.js`.
- **Strict typing & clean structure:** `@mts241alikhlash/eslint-config` forbids `any`, `as unknown`, `as never`, `Promise<unknown>`, and non-error/parser/type-guard `unknown` parameters by default. Feature modules split `types.ts` (aliases of generated `components['schemas']`), `api/`, `services/`, `schemas/` (Zod `z.infer`), `composables/` (`@tanstack/vue-query`), `components/` (inline `defineProps`/`defineEmits`), `views/`, `routes.ts`.
- **Zero comments, zero role branching, file size budget:** every `src/**/*.{ts,vue}` of the apps and shared packages has zero code comments, asks for permissions and never for role names, and stays within 220 non-empty lines. The one lint setup in `packages/eslint-config` checks this for all of them; an app or package adds no rules of its own.

### Contracts, naming & gates

- **English names:** names of files, functions, variables, types, API fields and tests are English in every package, and [GLOSSARY.md](GLOSSARY.md) gives the English word for each school term. `scripts/check-english-names.py` refuses an Indonesian name; data keys that must stay are listed per package in `scripts/english-names-baseline.json`.
- **Naming conventions:** root markdown `UPPERCASE`; `docs/**` lowercase `kebab-case`; Cargo crates and web packages `kebab-case`; `.rs` files/modules/SQL `snake_case`; Rust/TS types `PascalCase`; HTTP JSON `camelCase`; API enums & error codes `SCREAMING_SNAKE_CASE`.
- **Never edit generated files by hand:** edit DTOs/handlers and re-run `emit-openapi`, then `bun run api:generate`.
- **Full gate before claiming done:** it runs on GitHub, not on your computer. The only rule for it is [testing: full gate](docs/standards/testing.md#full-gate).
- **Git & GitHub:** Conventional Commits, zero AI attribution or `Co-Authored-By`, stage by path, and commit/push/touch GitHub only when the owner asks.
