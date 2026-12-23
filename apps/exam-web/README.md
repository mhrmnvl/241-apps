# exam-web

## Purpose

Istiqra: bank soal, paket soal, kegiatan & jadwal ujian/non-ujian, monitoring ruang & Berita Acara, penilaian & nilai offline, cetak dokumen A4, dan ujian CBT/SEB siswa.

Dev port `5181`.

## Depends on

- Packages: `@mts241alikhlash/exam-api`, `@mts241alikhlash/academic-api`, `@mts241alikhlash/student-api`, `@mts241alikhlash/identity-api`, `@mts241alikhlash/platform`, `@mts241alikhlash/ui`, `@mts241alikhlash/web-shared`.
- Services (API prefixes in `packages/vite-config/service-routes.js`): `identity-service` (`3000`), `academic-service` (`3200`), `student-service` (`3900`), `exam-service` (`4100`).
- Sign-on through `account-web`; registered in identity `SSO_APPS` (`exam=http://localhost:5181/oauth/callback`).

## Rules specific to this package

- Navigation splits Ujian (`/exam/...`, `meta.category = 'EXAM'`) and Non-ujian (`/classwork/...`, `meta.category = 'NON_EXAM'`), reusing shared views filtered by `route.meta.category`.
- All API calls use `createServiceClient` in `src/shared/api/clients.ts` (`examClient`, `academicClient`, `studentClient`, `identityClient`), `uploadFormData`, and `fetchAllPages` (`limit <= 100` enforced by Rust services). Zero `axios`, `vee-validate`, `vue-i18n`, or `@unovis/ts`.
- Strict typing via `@mts241alikhlash/eslint-config`: zero `any`, `as unknown`, `as never`, `Promise<unknown>`, or disallowed `unknown` params.
- Every non-test `src/**/*.{ts,vue}` file stays `<= 220` non-empty lines, zero code comments (`bun run check:comments`), and zero role-name branching (`src/__tests__/no-role-name-branching.spec.ts`).
- Full validation gate: `bun run --filter exam-web validate`.

## Gotchas

- `@source` lines in `packages/ui/src/app-base.css` are required for shared UI/platform classes; `scripts/tailwind-sources.spec.ts` checks compiled output.
- `VITE_SEB_QUIT_URL` must match the Quit URL in `.seb` configs when configured; empty disables the external quit link.
- `DataTable` renders both table cells and mobile cards (`[data-slot="data-table-cards"]`); scope interactive specs accordingly.
