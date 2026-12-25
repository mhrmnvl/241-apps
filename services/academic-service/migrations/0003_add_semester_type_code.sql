ALTER TABLE semester_types ADD COLUMN code VARCHAR(10);
UPDATE semester_types
SET code = CASE
  WHEN upper(name) IN ('ODD', 'GANJIL') THEN 'ODD'
  WHEN upper(name) IN ('EVEN', 'GENAP') THEN 'EVEN'
  WHEN sequence % 2 = 1 THEN 'ODD'
  ELSE 'EVEN'
END;
ALTER TABLE semester_types ALTER COLUMN code SET NOT NULL;
ALTER TABLE semester_types ADD CONSTRAINT semester_types_code_check CHECK (code IN ('ODD', 'EVEN'));
CREATE UNIQUE INDEX semester_types_code_active_key ON semester_types (code) WHERE deleted_at IS NULL;

UPDATE semester_types SET name = 'Ganjil' WHERE name = 'ODD';
UPDATE semester_types SET name = 'Genap' WHERE name = 'EVEN';
