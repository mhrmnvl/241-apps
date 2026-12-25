# academic-web

## Purpose

241 Academic SPA for MTs Persis 241 Al-Ikhlash: academic period management, education calendar, grades, curricula, subjects, time slots, classrooms, teaching assignments, class schedules, student and parent records, promotion, graduation, extracurriculars, achievements, and academic reference data.

## Depends on

- `@mts241alikhlash/ui` (UI primitives and theme), `@mts241alikhlash/platform` (SSO auth, profile, address, layout), `@mts241alikhlash/web-shared` (typed `createServiceClient`, error handler, menu visibility, breadcrumbs).
- `@mts241alikhlash/academic-api`, `@mts241alikhlash/student-api`, and `@mts241alikhlash/employee-api` (generated OpenAPI clients).
- Backend services: `identity-service` (`:3000`), `academic-service` (`:3200`), `student-service` (`:3900`), and `employee-service` (`:3800`). Local Vite dev server runs on port `5173`.

## Rules specific to this package

- All HTTP calls in `src/` use `createServiceClient` from `@mts241alikhlash/web-shared/utils/service-client` — zero `axios`.
- DTO types alias `components['schemas']` from the generated API packages per feature module.
- Strict typing via `@mts241alikhlash/eslint-config`: forbid `any`, `as unknown`, `as never`, `Promise<unknown>`, and non-error/parser/type-guard `unknown` parameters.
- Every non-test file in `src/**/*.{ts,vue}` stays at or below 220 non-empty lines (`src/__tests__/file-size-budget.spec.ts`), zero code comments (`bun run check:comments`), and zero role-name branching (`src/__tests__/no-role-name-branching.spec.ts`).
- Run `bun run --filter academic-web validate` before claiming done.

## Gotchas

- Backend paginated list endpoints clamp `limit` to `1..=100`; full-list fetches (dropdowns, rosters, enrollments, calendars, schedules, reference data) must use `fetchAllPages()` from `@mts241alikhlash/web-shared/utils/fetch-all-pages`.
- `AcademicCalendarDto.startTime` and `endTime` are serialized as `"HH:MM"`; always normalize display and form values via `extractHHMM()` from `@/shared/time`.
- Secondary lookup queries (such as `/employees`, `/semesters`, `/academic-calendar-types`, `/occupations`, `/competition-fields`, `/competition-levels`) must be gated on their respective permission codes so roles lacking secondary permissions never trigger unhandled 403 errors.
