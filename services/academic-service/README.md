# academic-service

## Purpose

Owns academic structure, curriculum, scheduling, and reference lists for MTs Persis 241 Al-Ikhlash: academic settings, academic years, semesters, semester rollovers, grades, subjects, subject groups and their order, curricula, classrooms, homeroom supervisors and structures, teaching assignments, time slots and schedules, academic calendars, extracurriculars, achievements, public summary, and 17 standardized reference lists.

## Depends on

- Workspace crate: `service-kit`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `employee-service`, `student-service`.
- PostgreSQL 16 (its own `academic` database).

## Rules of this service

- All 17 `SIMPLE_LISTS` reference tables are dispatched via a closed static allowlist enum (`SimpleListKind`), never raw dynamic table names.
- Schedule batch upsert (`PUT /schedules/by-classroom/{id}/batch`), bulk calendar deletion (`DELETE /academic-calendars/bulk`), and active year/semester toggles run atomically in PostgreSQL transactions.
- The public site shows a calendar entry only when `academic_calendars.is_public` is on. The service never turns it on by itself: an entry that does not say so stays private. The form of academic-web starts it on for a new entry whose type is a holiday.
- `GET /academic-public/achievements`, `/timetable` and `/calendar` are open to everyone and hold at most 60 achievements, 3,000 lessons and 300 entries. They never hold names, ids or classes of pupils, names of teachers, rooms, descriptions or ids of records. The portal reads the same three lists from `/academic-public/summary`.
- Rollover and batch schedule routes run under `ROLLOVER_REQUEST_TIMEOUT` (default 60s).

## Good to know

- Demo/dev CLI seeds (`--seed-reference-data`, `--seed-timetable`) refuse to run when `NODE_ENV=production`.
- An achievement is stored once per pupil and stays private until an editor marks it public. The site groups marked rows with the same name, field, level, rank and date, ignoring capitalization in the name and rank. One marked row is enough; the site shows no pupil count.
- In the timetable for the site a break replaces a lesson that runs at the same time, as on the timetable of academic-web. `order` is the place in the day, not the order of the time slot. A class without lessons is left out.
- The site shows this calendar next to the agenda of the portal. The same event entered in both places shows twice; nothing guesses at duplicates.
