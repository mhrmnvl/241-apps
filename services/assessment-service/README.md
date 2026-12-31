# assessment-service

## Purpose

Owns learning evaluation and grading workflows for MTs Persis 241 Al-Ikhlash: assessment items, category weights, student scores, exam-score sync/imports/adjustments, Kemenag RDM `.xlsx` workbook export/template fill/import and direct HTTP push, lesson attendances, extracurricular scores, cocurricular scores (Panca Cinta & DPL), homeroom records, final scores and the class ledger, semester report cards with frozen snapshots, print-ready JSON endpoints, and personal/institution dashboards. Use the [emitted contract](../../contracts/assessment/openapi.json) for the operation inventory and the [assessment standard](../../docs/standards/assessment.md) for cross-layer checks.

## Depends on

- Workspace crate: `service-kit`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `academic-service`, `student-service`, `employee-service`, and `presence-service` (gracefully degrades to `available: false` on `/attendances/suggestions`).
- PostgreSQL 16 (its own `assessment` database).

## Rules of this service

- Server-side PDF generation is removed; report cards (`GET /report-card-formats/classrooms/{classroomId}/data` and `.../enrollments/{enrollmentId}/data`), class ledger (`GET /homeroom/classrooms/{classroomId}/ledger`), and subject final scores (`GET /final-scores/classrooms/{classroomId}/subjects/{subjectId}`) return structured print-ready JSON for client-side `@media print`.
- The groups and the order of subjects come from `academic-service` (`POST /subject-layouts/by-subjects`) at the moment of reading, also for a published card. Without that answer, or with a subject missing from it, the reply is `SUBJECT_ORDER_UNAVAILABLE` (503); nothing is printed without groups. The empty rows of a card are the subjects taught in the class in that semester.
- RDM `.xlsx` operations are pure Rust (`rust_xlsxwriter` for workbook export, `zip` in-place worksheet XML patching for `POST /assessment-items/rdm/fill`, and a ZIP+XML reader enforcing a 30 MiB decompression budget for preview/import); upload routes cap multipart bodies at 3 MiB with a 2 MiB file limit. Direct HTTP push to self-hosted RDM (`GET/PUT /assessment-items/rdm/account`, `GET /assessment-items/rdm/push-status`, `POST /assessment-items/rdm/push/{teachingAssignmentId}`, `POST /assessment-items/rdm/push-all`) is enabled when both optional `RDM_BASE_URL` and 32-byte base64 `RDM_CREDENTIAL_KEY` (AES-256-GCM via `aws-lc-rs`) are configured, serialized by an in-process single-flight push lock.
- Rapor Digital PERSIS (`/persis-reports/...`, permission `persis-reports.manage`) fills the Excel files of an uploaded package ZIP. The app never signs in to the PERSIS website. Scores are the ones last sent to the homeroom teacher, not the published snapshot. A package is refused when its class, semester, year or student numbers differ, on upload and again on download. Only template version 3 is read. The ZIP may be 5 MiB, and 30 MiB unpacked.
- Excel files that came from outside are changed cell by cell with `shared/xlsx`, never rebuilt, so protection and formulas stay.
- Bulk, RDM, homeroom, final-score, report-card-format, report-card lifecycle, and institution dashboard routes run under `BULK_REQUEST_TIMEOUT` (default 60s, from 15s to 300s).
- Report card publish/unpublish operations freeze or clear `print_snapshot` and emit post-commit audit logs via `service_kit::audit_log::audit`.
- The principal who signs report cards comes from `employee-service` (`GET /employees/officials`, position code `PRINCIPAL`); a vacant position gives an empty signer.
