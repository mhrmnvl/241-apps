# exam-web

## Purpose

Istiqra: question bank, exam packages, activities and schedules for exams and class work, room monitoring and Berita Acara, grading and offline scores, A4 print documents, and the exam page of the students in the browser or in Safe Exam Browser.

## Rules of this app

- Exams live under `/exam/...` (`meta.category = 'EXAM'`) and class work under `/classwork/...` (`meta.category = 'NON_EXAM'`); both use the same views, filtered by `route.meta.category`.

## Good to know

- `VITE_SEB_QUIT_URL` (in an untracked `.env`, or at build time) must equal the quit URL in the `.seb` settings. Empty means no quit link.
