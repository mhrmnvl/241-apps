# finance-web

## Purpose

Keuangan MTs Persis 241 Al-Ikhlash: dasbor kas, transaksi kas harian (maker-checker dan unggah bukti), pindah kas dan pos, jurnal manual serta saldo awal, pengaturan pos/akun/periode dan paket tarif, tagihan dan tunggakan, pembayaran loket serta kuitansi, setor bendahara, tabungan santri, portal `/my-finance`, tarik PPDB dan gaji, anggaran RAPBM dan realisasi berbasis kas, serta laporan keuangan ISAK 35 dan ekspor Excel.

Dev port 5182.

## Depends on

- Packages: `@mts241alikhlash/finance-api`, `@mts241alikhlash/identity-api`, `@mts241alikhlash/platform`, `@mts241alikhlash/ui`, `@mts241alikhlash/web-shared`.
- Services (API prefixes in `packages/vite-config/service-routes.js`): `identity-service` and `finance-service` only.
- Sign-on through `account-web`; the app is registered in identity's `SSO_APPS` (`ssoApp: 'finance'`).

## Rules specific to this package

- Zero role-name branching (`TREASURER`, `FINANCE_STAFF`, `PRINCIPAL`, `SUPER_ADMIN`, `BENDAHARA`, `ADMIN`, `OPERATOR`) in `src/`; visibility and guards use `finance-*` permission codes only (`src/__tests__/no-role-name-branching.spec.ts`).
- Every non-test `.ts`/`.vue` file under `src/` stays at or below 220 non-empty lines (`src/__tests__/file-size-budget.spec.ts`) with zero code comments (`bun run check:comments`).
- `packages/vite-config/service-routes.js` gives this app only the `identity` and `finance` services; academic, student, and admission lookups are proxied by `finance-service` (`/finance-references/*`) so finance roles never trigger peer SSO app grants.
- API calls go through `src/shared/api/clients.ts` (`financeClient`, `identityClient` via `createServiceClient`), using contract paths and `unwrap*` with zero direct axios calls.
- All UI labels are written in Indonesian directly (zero `vue-i18n`); sidebar labels in `src/config/menuConfig.ts` stay at or below 26 characters.
- `src/style.css` imports `@mts241alikhlash/ui/app-base.css` (which holds the `@source` paths for `ui`, `platform`, and `web-shared`), plus `@media print` rules (`.no-print`, `.print-report`, `@page`, white print background).
- Routes (`src/features/`): `/`, `/transactions`, `/transactions/new`, `/transactions/:id/edit`, `/approvals`, `/transfers`, `/bills`, `/bills/:id`, `/payments`, `/payments/new`, `/deposits`, `/savings`, `/savings/:userId`, `/my-finance`, `/journals`, `/budgets`, `/budgets/:id`, `/integrations`, `/fee-configs`, `/reports/cashbook`, `/reports/fund-cashbook`, `/reports/accounting`, `/reports/arrears`, `/reports/savings`, `/settings/funds`, `/settings/accounts`, `/settings/periods`, and `/profile`.

## Gotchas

- A utility class used only inside `@mts241alikhlash/ui`, `@mts241alikhlash/platform`, or `@mts241alikhlash/web-shared` needs its `@source` directive in `packages/ui/src/app-base.css`; verified by `scripts/tailwind-sources.spec.ts`.
- `packages/vite-config/service-routes.js` drives both the Vite dev proxy and the emitted gateway routing manifest; run `bun run --filter finance-web routes:check` after prefix edits.
- Identity's `/school-units/letterhead` endpoint only requires authenticated JWT (no extra permission needed).
- Rust `finance-service` clamps paginated list endpoints to `limit <= 100` and omits `meta.totalPages`; use `computeTotalPages` and `billsService.listAllForRecap` for multi-page recaps.
