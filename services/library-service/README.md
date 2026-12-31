# library-service

## Purpose

Owns the school library domain for MTs Persis 241 Al-Ikhlash: book categories, book titles, physical copies, borrowing policies, loan circulation (borrow, return, renew, lost), fines, library clearance (`Bebas Pustaka`), self-service views (`/me/library`), and librarian dashboard summaries.

## Depends on

- Workspace crate: `service-kit`.
- Other services over HTTP (`x-provisioning-token`, narrow read models under `src/clients/`): `identity-service`, `student-service`, `employee-service`, `academic-service`.
- PostgreSQL 16 (its own `library` database).

## Rules of this service

- Overdue status is derived from `status = 'ACTIVE' AND due_date < today_jakarta`, never stored as a mutable status enum.
- `book_loans_one_active_per_copy_key` partial unique index plus `SELECT ... FOR UPDATE` on `book_copies` prevents concurrent double-borrowing.
- `loan_fines` uses `UNIQUE (loan_id, reason)` so simultaneous overdue and damaged returns record independent fines; marking a loan `LOST` creates `LOST_BOOK` only.
- All `library-*` permissions are `EXPLICIT_ONLY` in `identity-service`.
- `GET /library/public-titles` (`x-provisioning-token`) feeds the shelf on the public site: the 100 newest titles with title, author, category and whether a copy is free. Titles without a copy, or with only retired ones, stay away. Never add borrowers, copy codes or prices.
