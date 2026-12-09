# library-service

## Purpose

Owns the school library domain for MTs Persis 241 Al-Ikhlash: book categories, book titles, physical copies, borrowing policies, loan circulation (borrow, return, renew, lost), fines, library clearance (`Bebas Pustaka`), self-service views (`/me/library`), and librarian dashboard summaries.

Port 4300 locally; database `library` (6 tables: `book_categories`, `book_titles`, `book_copies`, `library_policies`, `book_loans`, `loan_fines`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, narrow read models under `src/platform/`): `identity-service`, `student-service`, `hr-service`, `academic-service`.
- PostgreSQL 16 (its own `library` database).

## Rules specific to this package

- Overdue status is derived from `status = 'ACTIVE' AND due_date < today_jakarta`, never stored as a mutable status enum.
- `book_loans_one_active_per_copy_key` partial unique index plus `SELECT ... FOR UPDATE` on `book_copies` prevents concurrent double-borrowing.
- `loan_fines` uses `UNIQUE (loan_id, reason)` so simultaneous overdue and damaged returns record independent fines; marking a loan `LOST` creates `LOST_BOOK` only.
- All `library-*` permissions are `EXPLICIT_ONLY` in `identity-service`; zero role-name branching anywhere in this crate.

## Gotchas

- Run `library-service --migrate` before starting the server on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `library-service --healthcheck`.
- Regenerate `contracts/library/openapi.json` via `cargo run -p library-service --bin library-emit-openapi -- --write contracts/library/openapi.json` after any DTO or route change.

## Open work

- `library-web` Vue frontend and production VPS registration (`services.json`, `compose.yaml`, `lock.json`) are deferred to the next project per Opsi A.
