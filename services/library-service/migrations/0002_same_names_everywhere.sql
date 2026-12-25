ALTER TABLE book_loans RENAME COLUMN issued_by_user_id TO issued_by_id;
ALTER TABLE book_loans RENAME COLUMN returned_by_user_id TO returned_by_id;
ALTER TABLE library_policies RENAME COLUMN updated_by_user_id TO updated_by_id;
ALTER TABLE loan_fines RENAME COLUMN handled_by_user_id TO handled_by_id;
