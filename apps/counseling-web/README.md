# counseling-web

## Purpose

Aplikasi BK & Kesantrian MTs Persis 241 Al-Ikhlash: dasbor ringkas pembinaan, profil pembinaan santri 360°, pelanggaran & kesiangan, kasus & catatan sesi konseling BK, surat internal & pengarsipan scan bertanda tangan, izin keluar-masuk santri, arsip kegiatan kesantrian, kode etik santri, dan pengaturan surat.

## Depends on

- `@mts241alikhlash/ui` (komponen UI dan tema), `@mts241alikhlash/platform` (SSO auth, profil, layout), `@mts241alikhlash/web-shared` (typed `createServiceClient`, `unwrap`, `unwrapPage`, `unwrapBlob`, error handler, menu visibility, breadcrumbs).
- `@mts241alikhlash/counseling-api` (generated client dari `contracts/counseling/openapi.json`).
- Backend `counseling-service` (Rust, lokal di port `4500`) serta `identity-service` untuk SSO dan referensi profil/wilayah.

## Rules specific to this package

- Seluruh panggilan HTTP di `src/` memakai `createServiceClient` dari `@mts241alikhlash/web-shared/utils/service-client` — nol `axios`, nol `vue-i18n` (label Bahasa Indonesia langsung di `src/shared/labels.ts` dan `.vue`).
- Lampiran terautentikasi (`GET /counseling-attachments/{id}/content`) wajib diambil melalui `useCounselingAttachment` dengan `parseAs: 'blob'` dan `unwrapBlob`, serta dibersihkan dengan `URL.revokeObjectURL`.
- Strict typing via `@mts241alikhlash/eslint-config`: larang `any`, `as unknown`, `as never`, `Promise<unknown>`, dan parameter `unknown` non-error/parser/type-guard di `.ts` maupun `.vue`.
- Setiap file sumber di `src/**/*.{ts,vue}` maksimal 220 baris non-kosong (`src/__tests__/file-size-budget.spec.ts`), nol komentar kode (`bun run check:comments`), dan nol cabang nama role (`src/__tests__/no-role-name-branching.spec.ts`).
- Validasi lengkap sebelum selesai: `bun run --filter counseling-web validate`.

## Gotchas

- `SignerRoleSlot` menggunakan literal `'PRINCIPAL'` dan `'COUNSELOR'` sebagai enum OpenAPI slot penandatangan surat; pemeriksaan role RBAC (`user.roles`, `roles.includes(...)`) tetap dilarang.
- Catatan sesi konseling bersifat sensitif dan hanya boleh diambil/ditampilkan jika izin `counseling-sessions.read-sensitive` dimiliki.

## Open work

- Integrasi gateway/deploy VPS pada fase migrasi bertahap.
