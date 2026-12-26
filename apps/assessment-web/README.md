# assessment-web

## Purpose

Penilaian: dashboards for teachers and students, daily items and scores, score weights, exam score adjustments, class attendance, extracurricular and cocurricular scores, homeroom data and the class ledger, final scores, report card settings and report cards with their print pages, the exchange with RDM, and Rapor Digital PERSIS (class roster, package upload, filled Excel files, subject mapping).

## Rules of this app

- Before you change a workflow, match it to its acceptance cases in [assessment workflows](docs/workflows.md). Keep drafts apart from active requirements.
- For score edits, publication, classroom locks, RDM or performance, check the [assessment review and regression cases](../../docs/standards/assessment.md) across the web and the service.
- The four print documents (Nilai Akhir, Legger, Rapor Kelas, Rapor Siswa) are drawn in the browser by `src/shared/print/` in a print tab of their own (`openPrintTab`, `writeAndPrintHtml`, `closePrintTab`); `paginateReportCardDocument` divides the pages, without inline scripts.

## Good to know

- `PUT /exam-scores/adjustments` and `PUT /final-scores/.../manual` answer 204. `POST /assessment-items/rdm/push-all` answers 202; the page then asks `/assessment-items/rdm/push-status` every three seconds.
- Lookups from other services (`/semesters`, `/classrooms`, `/subjects`, `/students`, `/student-enrollments`) run only when the person holds the permission; otherwise the page explains what is missing.
- `ReportCardView` reads `GET /classrooms` for a person without `homeroom-records.read` but with `classrooms.read`, and shows the publish actions only with `report-cards.publish`.
