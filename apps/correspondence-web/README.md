# correspondence-web

## Purpose

Aplikasi Persuratan MTs Persis 241 Al-Ikhlash: dasbor ringkas persuratan, surat keluar (draf, reservasi nomor, penerbitan, pembatalan, unggah eksternal, dan cetak A4), surat masuk, disposisi pegawai, kategori dan template surat (editor TipTap dan Surat Keputusan), serta pengaturan kop surat dan penandatangan.

## Depends on

- `@mts241alikhlash/ui` (komponen UI, form engine, dan tema), `@mts241alikhlash/platform` (SSO auth, profil, layout), `@mts241alikhlash/web-shared` (typed `createServiceClient`, `unwrap`, `unwrapPage`, `unwrapBlob`, `useQueryState`, error handler, menu visibility, breadcrumbs).
- `@mts241alikhlash/correspondence-api` (generated client dari `contracts/correspondence/openapi.json`).
- Dependensi lokal paket: `@tiptap/{core,extension-table,pm,starter-kit,vue-3}`, `dompurify`, dan `jsdom` (devDependency untuk pengujian `DOMPurify`), khusus `apps/correspondence-web/package.json` — bukan root catalog.
- Dev server lokal Vite di port `5184` dengan proxy ke backend `correspondence-service` (Rust, lokal di port `4400`) serta `identity-service` (lokal di port `3000`) untuk SSO dan referensi profil/wilayah.

## Architecture & Scripts

- Modul fitur (`src/features/correspondence/`): `dashboard`, `outgoing`, `incoming`, `my-dispositions`, `templates`, `settings` — masing-masing memisahkan `types.ts`, `api/`, `services/`, `schemas/`, `composables/`, `components/`, `views/`, dan `routes.ts` (10 rute fitur di `src/app/providers/router.ts`).
- Perintah Bun utama (`bun run --filter correspondence-web <script>`): `dev` (port `5184`), `build`, `lint`, `typecheck`, `test`, `check:comments`, `check:ui`, `routes:emit`, `routes:check`, dan `validate`.

## Rules specific to this package

- Seluruh panggilan HTTP di `src/` memakai `createServiceClient` dari `@mts241alikhlash/web-shared/utils/service-client` — nol `axios`, nol `vee-validate`, nol `vue-i18n`, nol import langsung `@tanstack/vue-table`.
- Aset surat dan scan terautentikasi wajib diambil dengan `parseAs: 'blob'` dan `unwrapBlob` serta dibersihkan dengan `URL.revokeObjectURL`.
- HTML surat yang dirender pada pratinjau/cetak A4 wajib disanitasi melalui `DOMPurify` (`sanitizeLetterHtml`).
- Strict typing via `@mts241alikhlash/eslint-config`: larang `any`, `as unknown`, `as never`, `Promise<unknown>`, dan parameter `unknown` non-error/parser/type-guard di `.ts` maupun `.vue`.
- Setiap file sumber non-test di `src/**/*.{ts,vue}` maksimal 220 baris non-kosong (`src/__tests__/file-size-budget.spec.ts`), nol komentar kode (`bun run check:comments`), dan nol cabang nama role (`src/__tests__/no-role-name-branching.spec.ts`).
- Validasi lengkap sebelum selesai: `bun run --filter correspondence-web validate`.

## Gotchas

- Font lokal `Amiri` (`/fonts/Amiri-Regular.woff2`, `/fonts/Amiri-Bold.woff2`) dimuat dari `public/fonts/` tanpa CDN eksternal agar cetak A4 teks Arab berjalan offline.
- Tanda tangan dan stempel digital hanya boleh dikirim/diaktifkan bila pengguna memiliki izin `correspondence-letters.sign-digital`.

## Open work

- Integrasi gateway/deploy VPS pada fase migrasi bertahap.
