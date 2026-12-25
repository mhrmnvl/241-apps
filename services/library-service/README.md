# library-service

## Purpose

Owns the school library domain for MTs Persis 241 Al-Ikhlash: book categories, book titles, physical copies, borrowing policies, loan circulation (borrow, return, renew, lost), fines, library clearance (`Bebas Pustaka`), self-service views (`/me/library`), and librarian dashboard summaries.

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, narrow read models under `src/clients/`): `identity-service`, `student-service`, `employee-service`, `academic-service`.
- PostgreSQL 16 (its own `library` database).

## Rules of this service

- Overdue status is derived from `status = 'ACTIVE' AND due_date < today_jakarta`, never stored as a mutable status enum.
- `book_loans_one_active_per_copy_key` partial unique index plus `SELECT ... FOR UPDATE` on `book_copies` prevents concurrent double-borrowing.
- `loan_fines` uses `UNIQUE (loan_id, reason)` so simultaneous overdue and damaged returns record independent fines; marking a loan `LOST` creates `LOST_BOOK` only.
- All `library-*` permissions are `EXPLICIT_ONLY` in `identity-service`.
