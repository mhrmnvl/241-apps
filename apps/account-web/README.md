# account-web

## Purpose

Aplikasi 241 Akun MTs Persis 241 Al-Ikhlash: gerbang login SSO terpusat, peluncur 12 aplikasi Bento berbasis hak akses, ringkasan profil dan agenda opsional, serta manajemen profil dan kata sandi mandiri.

## Depends on

- `@mts241alikhlash/ui` (komponen UI, form engine, tema), `@mts241alikhlash/platform` (auth, profil, layout), `@mts241alikhlash/web-shared` (typed `createServiceClient`, `unwrap`, `useQueryState`, error handler).
- `@mts241alikhlash/identity-api` (generated client dari `contracts/identity/openapi.json`).
- Dev server lokal Vite di port `5180` dengan proxy ke backend `identity-service` (Rust, port `3000`) dan `portal-service` (opsional untuk agenda).

## Architecture & Scripts

- Modul fitur (`src/features/account/`): katalog 12 aplikasi (`catalog/launcherCatalog.ts`), komponen peluncur (`LauncherHeroPanel`, `LauncherAppGrid`, `LauncherAppTile`, `LauncherAgendaList`), composables (`useLauncherApps`, `useLauncherClock`), layanan login/agenda, serta tampilan `LauncherView` dan `AccountLoginView`.
- Perintah Bun utama (`bun run --filter account-web <script>`): `dev` (port `5180`), `build`, `lint`, `typecheck`, `test`, `check:comments`, `check:ui`, `routes:emit`, `routes:check`, dan `validate`.

## Rules specific to this package

- Seluruh panggilan HTTP memakai `createServiceClient` dari `@mts241alikhlash/identity-api` / `@mts241alikhlash/web-shared` — nol `axios`, nol `vue-i18n`, nol `vee-validate`.
- Strict typing via `@mts241alikhlash/eslint-config`: nol `any`, `as unknown`, `as never`, atau `Promise<unknown>`.
- Setiap file sumber non-test di `src/**/*.{ts,vue}` maksimal 220 baris non-kosong (`src/__tests__/file-size-budget.spec.ts`), nol komentar kode (`bun run check:comments`), dan nol cabang nama role (`src/__tests__/no-role-name-branching.spec.ts`).
- Validasi lengkap sebelum selesai: `bun run --filter account-web validate`.

## Gotchas

- Agenda dari `portal-service` bersifat opsional (gagal diam-diam tanpa memblokir peluncur jika `portal-service` tidak aktif).

## Open work

- Integrasi gateway/deploy VPS pada fase migrasi bertahap.
