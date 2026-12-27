# academic-web

## Purpose

Akademik: academic years and semesters, education calendar, grades, curricula, subjects, time slots, classrooms, teaching assignments, class schedules, student and parent records, promotion, graduation, extracurriculars, achievements and academic reference data.

## Good to know

- `AcademicCalendarDto.startTime` and `endTime` arrive as `"HH:MM"`; normalize display and form values with `extractHHMM()` from `@/shared/time`.
- Lookups from other permission areas (`/employees`, `/semesters`, `/academic-calendar-types`, `/occupations`, `/competition-fields`, `/competition-levels`) run only when the person holds the permission, so a role without it never sees a 403.
- The graduation page asks `library-service` for open loans and fines per class. It asks only when the person holds `library-clearance.read` and the library app is installed (`SSO_APPS`). It warns; it does not block the graduation.
