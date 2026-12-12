# admission-web

## Purpose

Aplikasi Penerimaan Santri Baru (PSB) MTs Persis 241 Al-Ikhlash: halaman depan publik dan pratinjau draf CMS, registrasi dan portal pendaftar 7 langkah, pendaftaran terbantu oleh staf, dasbor statistik PSB, pengelolaan katalog (gelombang, pengumuman, rekening pembayaran, jenis berkas, unduhan, halaman depan), serta antrean operasional (pendaftar, pembayaran, verifikasi berkas, berkas susulan, keputusan, dan daftar ulang / NIS).

## Depends on

- `@mts241alikhlash/ui` (komponen UI, form engine Standard Schema/Zod, dan tema), `@mts241alikhlash/platform` (auth, profil, layout), `@mts241alikhlash/web-shared` (`createServiceClient`, `unwrap`, `unwrapPage`, `unwrapBlob`, `useQueryState`, error handler, menu visibility, breadcrumbs).
- `@mts241alikhlash/admission-api`, `@mts241alikhlash/academic-api`, `@mts241alikhlash/identity-api` (generated client dari `contracts/{admission,academic,identity}/openapi.json`).
- Dev server lokal Vite di port `5175` dengan proxy ke backend `admission-service` (port `3700`), `academic-service` (port `3200`), dan `identity-service` (port `3000`).

## Architecture & Scripts

- Modul fitur berada di `src/features/admission/` terbagi per domain (`shared`, `auth`, `landing`, `landing-admin`, `applicant`, `applications`, `waves`, `bank-accounts`, `document-types`, `downloads`, `announcements`, `document-reviews`, `decisions`, `enrollments`, `late-documents`, `payments`, `stats`).
- Server state dikelola oleh `@tanstack/vue-query`, filter/tab/paginasi halaman di URL query via `useQueryState`, state auth/profil global di Pinia (`@mts241alikhlash/platform`), dan state dialog lokal di `ref()`.
- Perintah Bun utama (`bun run --filter admission-web <script>`): `dev` (port `5175`), `build`, `lint`, `typecheck`, `test`, `check:comments`, `check:ui`, `routes:emit`, `routes:check`, dan `validate`.

## Rules specific to this package

- Seluruh panggilan HTTP di `src/` memakai `createServiceClient` dari `@mts241alikhlash/web-shared/utils/service-client` — nol `axios`, nol `vee-validate`, nol `vue-i18n`, nol import langsung `@tanstack/vue-table`.
- Pratinjau dan unduhan berkas terautentikasi (`GET /admissions/files/{fileId}`) memakai `parseAs: 'blob'` dengan `unwrapBlob` serta mencabut object URL lewat `URL.revokeObjectURL` saat dialog ditutup atau komponen di-unmount.
- Strict typing via `@mts241alikhlash/eslint-config`: larang `any`, `as unknown`, `as never`, `Promise<unknown>`, dan parameter `unknown` non-error/parser/type-guard di `.ts` maupun `.vue`.
- Setiap file sumber non-test di `src/**/*.{ts,vue}` maksimal 220 baris non-kosong (`src/__tests__/file-size-budget.spec.ts`), nol komentar kode (`bun run check:comments`), dan nol cabang nama role (`src/__tests__/no-role-name-branching.spec.ts`).
- Validasi lengkap sebelum selesai: `bun run --filter admission-web validate`.

## Gotchas

- **8 field alamat wajib (termasuk kode pos 5 digit):** formulir pendaftar (`addressSchema`) mewajibkan `street`, `rt`, `rw`, `postalCode` (`^\d{5}$`), `provinceCode`, `regencyCode`, `districtCode`, dan `villageCode` (termasuk orang tua hidup yang alamatnya tidak sama dengan santri) agar daftar ulang ke `student-service` selalu lengkap.
- **`PatchField` explicit `null`:** perubahan formulir mengirim `null` eksplisit untuk field opsional yang dikosongkan agar `admission-service` Rust menghapus nilai di kolom terkait (bukan mengabaikannya).
- **Landing JSONB `Record<string, never>`:** tipe OpenAPI untuk konten halaman depan (`hero`, `stats`, `about`, dst.) di-parse lewat decoder Zod di `landing/schemas/landingSchemas.ts` dengan fallback `LANDING_DEFAULTS` tanpa cast `as unknown`.
- **QueueResponse `meta.counts`:** antrean pembayaran, verifikasi berkas, berkas susulan, keputusan, dan daftar ulang memakai `unwrapPage<Row, Meta>` agar `meta.counts`, `meta.years`, dan `meta.datesMissing` tetap bertipe ketat.
- **Pemulihan sinkronisasi NIS 2-pass:** bila `POST /admissions/enrollments/nis` mengembalikan `failed.length > 0`, banner pemulihan memicu panggilan kedua `{ academicYearId, expectedChanges: 0, syncStudents: true }`.
- **Fallback 403 `/academic-years`:** admin PSB tanpa izin `academic-years.read` tetap bisa membuka halaman statistik dan gelombang karena `getAcademicYears()` mengembalikan daftar kosong saat status `403/502/503`.
