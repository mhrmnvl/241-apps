# admission-web

## Purpose

PPDB: the public front page with a draft preview, sign-up and the seven-step form for applicants, registration by staff, statistics, catalogs (waves, announcements, bank accounts, document types, downloads, front page) and the work queues (applicants, payments, document checks, late documents, decisions, enrollment and NIS).

## Rules of this app

- Private files (`GET /admissions/files/{fileId}`) are read with `parseAs: 'blob'` and `unwrapBlob`; revoke the object URL when the dialog closes or the component unmounts.

## Good to know

- The applicant's address needs all eight fields, with a five-digit postal code, also for a living parent with another address. Enrollment into `student-service` depends on it.
- An optional field that was emptied is sent as `null`, so the service clears the column.
- The front page content has the type `Record<string, never>` in the contract; `landing/schemas/landingSchemas.ts` decodes it with Zod and falls back to `LANDING_DEFAULTS`.
- The work queues use `unwrapPage<Row, Meta>` so `meta.counts`, `meta.years` and `meta.datesMissing` keep their types.
- When `POST /admissions/enrollments/nis` answers with `failed.length > 0`, the recovery banner sends `{ academicYearId, expectedChanges: 0, syncStudents: true }` once more.
- `getAcademicYears()` answers an empty list on 403, 502 and 503, so an admin without `academic-years.read` can still open the statistics and waves.
