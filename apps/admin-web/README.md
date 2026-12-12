# admin-web

## Purpose

**241 Console** — platform administration SPA for MTs Persis 241 Al-Ikhlash covering dashboard summaries, user accounts & role assignments, role management with a 13-app permission matrix, permission catalog sync, school unit profile & Leaflet location map, master reference data (school unit types, religions, blood types), uploaded files, and audit logs.

## Depends on

- `@mts241alikhlash/ui` (UI components, `useForm`/`FloatingField` form engine, theme), `@mts241alikhlash/platform` (SSO auth, profile, layout, queryClient), `@mts241alikhlash/web-shared` (`createServiceClient`, `unwrap`, `unwrapPage`, `unwrapBlob`, `useQueryState`, error handling, menu visibility, breadcrumbs).
- Generated OpenAPI clients: `@mts241alikhlash/identity-api`, `@mts241alikhlash/portal-api`, and `@mts241alikhlash/inventory-api`.
- App-local dependency: `leaflet` + `@types/leaflet` (used only by `SchoolLocationMap.vue`, not in root catalog).
- Local Vite dev server on port `5178` proxying to `identity-service` (:3000), `portal-service` (:3600), and `inventory-service` (:3300).

## Architecture & Scripts

- Feature modules under `src/features/`: `dashboard`, `user-role`, `role`, `permission`, `school-unit`, `reference-data` (shared internal CRUD), `school-unit-type`, `religion`, `blood-type`, `file`, and `audit-log`.
- Primary Bun scripts (`bun run --filter admin-web <script>`): `dev` (port `5178`), `build`, `lint`, `typecheck`, `test`, `check:comments`, `check:ui`, `routes:emit`, `routes:check`, and `validate`.

## Rules specific to this package

- All HTTP calls in `src/` use `createServiceClient` from `@mts241alikhlash/web-shared/utils/service-client` — zero `axios`, zero `vee-validate`, zero `vue-i18n`, zero `@unovis/ts`, zero direct `@tanstack/vue-table` imports.
- Strict typing via `@mts241alikhlash/eslint-config`: zero `any`, `as unknown`, `as never`, `Promise<unknown>`, or non-error/parser/type-guard `unknown` parameters.
- Every non-test source file in `src/**/*.{ts,vue}` stays at or below 220 non-empty lines (`src/__tests__/file-size-budget.spec.ts`), zero code comments (`bun run check:comments`), and zero role-name branching (`src/__tests__/no-role-name-branching.spec.ts`).
- Full validation gate: `bun run --filter admin-web validate`.

## Gotchas

- `GET /users` currently returns `UserPublicResponseDto` without `profile.name` or `userRoles`, and `GET /audit-logs` returns `userId` without nested `user.identifier`. The UI strictly follows the OpenAPI contract without N+1 profile enrichment; role assignment uses explicit `POST /roles/{id}/assign` and `DELETE /roles/{id}/users/{userId}` actions gated by `roles.assign`.
- `DELETE /school-unit-types/{id}` requires `school-units.update` in `identity-service`, and `GET /permissions` requires `roles.read`.
- `DELETE /files/{id}` may return `409 FILE_IN_USE` with a `references` list; the UI surfaces referencing labels cleanly.
