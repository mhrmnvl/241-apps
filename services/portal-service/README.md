# portal-service

## Purpose

Owns the public website backend, CMS editorial workflows, media authorization, live school profile snapshot aggregation, and crawler metadata endpoints for MTs Persis 241 Al-Ikhlash: files upload/library, authorized public/profile media access, post categories and tags, news/articles/announcements with slug history and scheduling, gallery albums and photos, agenda entries, stories of the school community, works of students, one message to the students per employee, static pages with navigation ordering, draft/published school profile with live snapshots, homepage section configuration, unified public search, page meta resolution, JSON/XML sitemaps, `robots.txt`, and the small page with title and picture that a link preview reads.

## Depends on

- Workspace crate: `service-kit`.
- PostgreSQL 16 (its own `portal` database).
- Other services over HTTP (`x-provisioning-token`): required `identity-service` (`IDENTITY_SERVICE_URL`) for token introspection, audit logs, author profile lookup, and unit profile; optional `academic-service` (`ACADEMIC_SERVICE_URL`), `employee-service` (`EMPLOYEE_SERVICE_URL`), and `student-service` (`STUDENT_SERVICE_URL`) for live school profile snapshots (degrading missing/failing slices cleanly to `null` with 5-minute TTL caching and 1-hour stale-if-error fallback). `clients/employee_directory.rs` reads names, positions and groups of employees with the same times; it drops `nip` and `userId`, and without an answer the public messages stay away.
- Optional `admission-service` (`ADMISSION_SERVICE_URL`) and `library-service` (`LIBRARY_SERVICE_URL`) for `GET /portal/public/admission` and `GET /portal/public/library-titles`, with the same times. What these apps manage is read from them and never typed again in the portal. An app that is not set or does not answer gives empty lists; `waves` is then `null`, because an empty list means that no wave is open. `clients/kept_answer.rs` holds the last good answer for every such client.
- Crate `persis-times`: prayer times, Hijri calendar (MABIMS) and qibla of Persis (Persatuan Islam). It keeps large tables in the binary and needs CPU time, so it runs in `spawn_blocking`.
- S3-compatible object storage (`service_kit::storage::HttpS3Storage`) plus pure-Rust SigV4 presigned GET URLs (`S3_PUBLIC_ENDPOINT`, `S3_SIGNED_URL_TTL`).

## Rules of this service

- Public visibility is always derived at read time (`deleted_at IS NULL AND status IN ('SCHEDULED','PUBLISHED') AND published_at IS NOT NULL AND published_at <= NOW()`), and missing/unpublished items return `404` across content endpoints, `/portal/public/media/{fileId}`, search, meta, sitemap, and 301 historical slug redirects.
- HTML bodies are sanitized on write via `ammonia`, allowing single-leading-`/` relative URLs (`/portal/public/media/...`) and blocking protocol-relative `//`, scripts, and unsafe schemes.
- The school profile is one JSON document. `structure`, `downloads` and every list or part after them in `SchoolProfileEditorialDto` are empty in the defaults, because examples there would appear on the live site as real data. When one of them is stored broken, only that one is read as empty and logged; a broken text elsewhere falls back to the default texts. Pictures of the profile are images, downloads are PDF files, and both are checked on saving and on publishing. `dayActivities` is stored in the order of the time and stays between 05:00 and 21:00, the ends of the slider on the site. `video` keeps only the id of a YouTube video. The ways to help refuse eight digits in a row, so nobody can pass off a bank account as the one of the school.
- Saving, publishing and discarding the profile need the `draftUpdatedAt` and `publishedAt` that the page has loaded. When they are not the stored ones, somebody else was faster and the answer is 409 `PROFILE_CHANGED`. Leaving both out means "I saw a profile that nobody has saved yet".
- Persis is the source of prayer times and Hijri dates. `prayer_calendar` answers with the values of `persis-times` or refuses with `PRAYER_CALENDAR_UNAVAILABLE`; never put another formula or calendar beside it. The safety minutes and the height above sea level are constants in `prayer_calendar/domain/prayer.rs`. The height is the one of the school (670 m, Open-Meteo Elevation API, the source that Persis uses) and moves sunrise and maghrib by up to five minutes: change it when the school moves. The Hijri months are computed once a day. A month of times is open for this month and the eleven after it, and the Hijri months cover all of those days.
- The signed link of a PDF carries the original name of the file, so that a visitor saves it under that name; it still opens in the browser first. Pictures get no name.
- Short content without an own page (`stories`, `works`, `employee_messages`) shares its table steps, lists and counts in `src/shared/content`. A new module of that form adds its table to `ContentTable` and keeps its own fields, limits and permissions.
- Router enforces `1 MiB` on JSON/crawler routes and `6 MiB` (`5 MiB` magic-byte-validated file payload) on `/files/upload` and `/portal/school-profile/images`.
- A single graceful-shutdown background loop runs every 60 seconds (`normalize_due_scheduled`) to promote due `SCHEDULED` posts, agendas, albums, stories, works, and employee messages to `PUBLISHED`.

## Good to know

- `/sitemap.xml`, `/robots.txt`, and the link preview pages (`GET /` and every other address) are intentionally excluded from `contracts/portal/openapi.json`. The gateway sends only link preview programs to those pages (`linkPreviews` in `infra/hosts.json`); visitors and search engines get `portal-web`.
