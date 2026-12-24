# assessment-service

## Purpose

Owns learning evaluation and grading workflows for MTs Persis 241 Al-Ikhlash: assessment items, category weights, student scores, exam-score sync/imports/adjustments, Kemenag RDM `.xlsx` workbook export/template fill/import and direct HTTP push, lesson attendances, extracurricular scores, cocurricular scores (Panca Cinta & DPL), homeroom records, final scores and legger, semester report cards with frozen snapshots, print-ready JSON endpoints, and personal/institution dashboards. Use the [emitted contract](../../contracts/assessment/openapi.json) for the operation inventory and the [assessment standard](../../docs/standards/assessment.md) for cross-layer checks.

Port `4000` locally; database `assessment` (19 tables, idempotent baseline seed for `rdm_settings` in `0001_create_assessment_schema.sql`, plus `rdm_accounts` and `rdm_pushes` in `0002_add_exam_event_and_rdm_push.sql` and the two `persis_report_*` tables in `0005_add_persis_report.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `academic-service`, `student-service`, `hr-service`, and `presence-service` (gracefully degrades to `available: false` on `/attendances/suggestions`).
- PostgreSQL 16 (its own `assessment` database).

## Rules specific to this package

- Server-side PDF generation is removed; report cards (`GET /report-card-formats/classrooms/{classroomId}/data` and `.../enrollments/{enrollmentId}/data`), legger (`GET /homeroom/classrooms/{classroomId}/legger`), and subject final scores (`GET /final-scores/classrooms/{classroomId}/subjects/{subjectId}`) return structured print-ready JSON for client-side `@media print`.
- RDM `.xlsx` operations are pure Rust (`rust_xlsxwriter` for workbook export, `zip` in-place worksheet XML patching for `POST /assessment-items/rdm/fill`, and a ZIP+XML reader enforcing a 30 MiB decompression budget for preview/import); upload routes cap multipart bodies at 3 MiB with a 2 MiB file limit. Direct HTTP push to self-hosted RDM (`GET/PUT /assessment-items/rdm/account`, `GET /assessment-items/rdm/push-status`, `POST /assessment-items/rdm/push/{teachingAssignmentId}`, `POST /assessment-items/rdm/push-all`) is enabled when both optional `RDM_BASE_URL` and 32-byte base64 `RDM_CREDENTIAL_KEY` (AES-256-GCM via `aws-lc-rs`) are configured, serialized by an in-process single-flight push lock.
- Rapor Digital PERSIS (`/persis-reports/...`, permission `persis-reports.manage`) fills the Excel files of an uploaded package ZIP. The app never signs in to the PERSIS website. Scores are the ones last sent to the homeroom teacher, not the published snapshot. A package is refused when its class, semester, year or student numbers differ, on upload and again on download. Only template version 3 is read. The ZIP may be 5 MiB, and 30 MiB unpacked.
- Excel files that came from outside are changed cell by cell with `shared/xlsx`, never rebuilt, so protection and formulas stay.
- Bulk, RDM, homeroom, final-score, rapor-format, report-card lifecycle, and institution dashboard routes run under `BULK_REQUEST_TIMEOUT_SECS` (default 60s, clamped `15..=300`s); local pagination allows `limit` `1..=1000` (default 10).
- Report card publish/unpublish operations freeze or clear `rapor_snapshot` and emit post-commit audit logs via `platform_core::audit_log::safe_write_audit`.
- Zero role-name branching or role literals in `.rs` files; permissions are checked via `platform_core::access_control::assert_permissions`, and the principal who signs report cards comes from hr-service (`GET /employees/officials`, position code `PRINCIPAL`); a vacant position gives an empty signer.

## Gotchas

- Run `assessment-service --migrate` before starting on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `assessment-service --healthcheck`.
- Regenerate `contracts/assessment/openapi.json` via `cargo run -p assessment-service --bin assessment-emit-openapi -- --write contracts/assessment/openapi.json` after any DTO or route change.

## Open work

- [assessment-web](../../apps/assessment-web/README.md) is the existing web consumer. Verify production registration separately during cutover.
