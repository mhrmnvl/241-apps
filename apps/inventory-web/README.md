# inventory-web

## Purpose

241 Inventory SPA for MTs Persis 241 Al-Ikhlash: asset and unit management, physical label printing, loan circulation and history, tiered approval workflows, and inventory reference data.

## Depends on

- `@mts241alikhlash/ui` (UI primitives and theme), `@mts241alikhlash/platform` (SSO auth, profile, layout), `@mts241alikhlash/web-shared` (typed `createServiceClient`, error handler, menu visibility, breadcrumbs).
- `@mts241alikhlash/inventory-api` (generated client from `contracts/inventory/openapi.json`).
- Backend `inventory-service` (Rust, local port `3300`) and `identity-service` (local port `3000`) for SSO authentication and profile data. Local Vite dev server runs on port `5174`.

## Rules specific to this package

- All HTTP calls in `src/` use `createServiceClient` from `@mts241alikhlash/web-shared/utils/service-client` — zero `axios`.
- DTO types alias `components['schemas']` from `@mts241alikhlash/inventory-api` per feature module (`src/features/inventory/*/types.ts`).
- Strict typing via `@mts241alikhlash/eslint-config`: forbid `any`, `as unknown`, `as never`, `Promise<unknown>`, and non-error/parser/type-guard `unknown` parameters.
- Every non-test file in `src/**/*.{ts,vue}` stays at or below 220 non-empty lines (`src/__tests__/file-size-budget.spec.ts`), zero code comments (`bun run check:comments`), and zero role-name branching (`src/__tests__/no-role-name-branching.spec.ts`).
- Run `bun run --filter inventory-web validate` before claiming done.

## Gotchas

- `inventory-service` clamps `limit` to `1..=100` on paginated lists; list screens sync `page`/`limit` via `useQueryState`, and multi-page selectors (`AssetLabelPrintView`, `LoanCreateView`) persist selections in an external `Map` (`usePersistentSelection`).
- The asset list and label page send `includeUnits: false` and read totals from `_count` (`units`, `available`); `AssetLabelPrintView` loads the units of the selected assets only when it prints.
- Optional fields cleared on `PATCH` (`brand`, `model`, `notes`, `barcode`, `building`, `room`, `rack`, `description`, `fundingSourceId`, `systemKey`) must send explicit `null` (`blankToNull`) to clear `PatchField<T>` columns in PostgreSQL.
- `InventoryAssetUnitDto` nests minimal `InventoryRefSummaryDto` (`{ id, code, name }`); `allowTransactions`, `building`, and `isUsable` are enriched from `useInventoryMetadata` with graceful fallback when `inventory-reference-data.read` is absent.
- System statuses (`systemKey != null`) lock `systemKey` (and `allowTransactions` when non-`AVAILABLE`) on edit and hide delete; units locked in `LOAN_PENDING`/`LOANED` disable status changes and deletion.
