ALTER TABLE files RENAME COLUMN uploaded_by TO uploaded_by_id;
ALTER TABLE files RENAME CONSTRAINT files_uploaded_by_fkey TO files_uploaded_by_id_fkey;
