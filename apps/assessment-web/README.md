# assessment-web

## Purpose

241 Assessment SPA for MTs Persis 241 Al-Ikhlash: teacher/student dashboards, daily assessment items and grading, score weights, exam score adjustments, class attendance input/recap/trend, extracurricular and cocurricular scores, homeroom report data and legger, final scores, report card format settings, student report cards, client-side report card/legger/final-score printing, RDM score exchange / push workflows, and Rapor Digital PERSIS packages (class roster, package upload, filled Excel files, subject mapping).

Dev port `5179`.

## Depends on

- Packages: `@mts241alikhlash/assessment-api`, `@mts241alikhlash/academic-api`, `@mts241alikhlash/student-api`, `@mts241alikhlash/platform`, `@mts241alikhlash/ui`, `@mts241alikhlash/web-shared`.
- Services (API prefixes in `packages/vite-config/service-routes.js`): `identity-service` (`3000`), `academic-service` (`3200`), `student-service` (`3900`), `assessment-service` (`4000`).
- Sign-on through `account-web`; registered in identity `SSO_APPS` (`assessment=http://localhost:5179/oauth/callback`).

## Rules specific to this package

- All HTTP calls use `createServiceClient` in `src/shared/api/clients.ts` (`assessmentClient`, `academicClient`, `studentClient`), `uploadFormData`, `unwrap`, `unwrapPage`, and `fetchAllPages` (`limit <= 100` enforced by `academic-service` and `student-service`). Zero `axios`, `vee-validate`, `vue-i18n`, `@unovis/vue`, `@unovis/ts`, or `date-fns`.
- Server state uses `@tanstack/vue-query`; `pinia` is retained solely for `@mts241alikhlash/platform`.
- Forms use `@mts241alikhlash/ui/form` (`useForm`, `FloatingField`, Zod 4).
- All 4 print documents (Nilai Akhir, Legger, Rapor Kelas, Rapor Siswa) render client-side via `src/shared/print/` in a standalone print tab (`openPrintTab`, `writeAndPrintHtml`, `closePrintTab`) with TypeScript DOM reflow pagination (`paginateRaporDocument`, zero inline `<script>`). Static print assets live in `public/{kop-surat.jpg,madrasah-cover-logo.png,madrasah-kop-logo.png}`.
- Strict typing via `@mts241alikhlash/eslint-config`: zero `any`, `as unknown`, `as never`, `Promise<unknown>`, or unpermitted `unknown` params.
- Follow the [app rules](AGENTS.md) and [workflow checks](docs/workflows.md). Automated checks cover non-test file sizes (`src/__tests__/file-size-budget.spec.ts`), code comments (`bun run check:comments`), UI overrides (`bun run check:ui`) and role-name branching (`src/__tests__/no-role-name-branching.spec.ts`).
- Check of this app: `bun run --filter assessment-web validate`.

## Gotchas

- `@source` lines in `packages/ui/src/app-base.css` are required for shared UI/platform classes; `scripts/tailwind-sources.spec.ts` checks compiled output.
- Rust `GET /exam-scores` returns `PaginatedResponse_ExamScoreDto` (`meta.total`), `PUT /exam-scores/adjustments` and `PUT /final-scores/.../manual` return `204 No Content`, and `POST /assessment-items/rdm/push-all` returns `202 Accepted` followed by 3-second polling of `/assessment-items/rdm/push-status`.
- Secondary cross-service lookup queries (`/semesters`, `/classrooms`, `/subjects`, `/students`, `/student-enrollments`) are permission-gated (`can(...)`) with inline Indonesian fallback alerts so standalone roles never trigger unhandled 400/403 requests.
- `RaporView` falls back to `GET /classrooms` when `!can('homeroom-records.read') && can('classrooms.read')` and gates row-level publish actions on `can('report-cards.publish')`.
- `AttendanceRecapTable` omits `NIS` and `AttendanceDetailDialog` / `MyAttendanceView` degrade without `schedule.timeSlot` until backend DTOs expose those fields.
