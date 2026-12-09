# library-web

## Purpose

Perpustakaan MTs Persis 241 Al-Ikhlash: katalog buku dan eksemplar, sirkulasi peminjaman/pengembalian/perpanjangan/hilang, denda, laporan bebas pustaka per kelas, kebijakan peminjaman, dasbor ringkas, dan portal peminjam untuk santri serta pegawai.

## Depends on

- `@mts241alikhlash/ui` (komponen UI dan tema), `@mts241alikhlash/platform` (SSO auth, profil, layout), `@mts241alikhlash/web-shared` (typed `createServiceClient`, error handler, menu visibility, breadcrumbs).
- `@mts241alikhlash/library-api` (generated client dari `contracts/library/openapi.json`).
- Backend `library-service` (Rust, lokal di port `4300`) serta `identity-service` / `academic-service` / `student-service` untuk SSO dan referensi santri, pegawai, kelas, semester.

## Rules specific to this package

- Seluruh panggilan HTTP di `src/` memakai `createServiceClient` dari `@mts241alikhlash/web-shared/utils/service-client` — nol `axios`.
- Tipe DTO/API di-alias dari `components['schemas']` milik `@mts241alikhlash/library-api` dan dipisah per modul fitur (`src/features/library/*/types.ts`).
- Strict typing via `@mts241alikhlash/eslint-config`: larang `any`, `as unknown`, `as never`, `Promise<unknown>`, dan parameter `unknown` non-error/parser/type-guard di `.ts` maupun `.vue`.
- Setiap file sumber di `src/**/*.{ts,vue}` maksimal 220 baris non-kosong (`src/__tests__/file-size-budget.spec.ts`), nol komentar kode (`bun run check:comments`), dan nol cabang nama role (`src/__tests__/no-role-name-branching.spec.ts`).
- Validasi lengkap sebelum selesai: `bun run --filter library-web validate`.

## Gotchas

- `FormattedNumberInput` dengan prop `numeric` mengeluarkan `0` saat dikosongkan — field numerik opsional seperti `publishYear` wajib melewati `normalizePublishYear` agar menjadi `null`.
- Edit eksemplar buku (`EditCopyDialog`) dan edit judul mengirim `null` eksplisit pada field opsional yang dikosongkan agar `PATCH` di `library-service` membersihkan kolom.
- Endpoint `/me/library/fines` memakai izin `library-loans.read-own` (tidak ada permission terpisah `library-fines.read-own`).

## Open work

- Integrasi gateway/deploy VPS pada fase migrasi bertahap.
