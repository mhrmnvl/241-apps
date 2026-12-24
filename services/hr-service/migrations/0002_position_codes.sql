ALTER TABLE positions ADD COLUMN code VARCHAR(40)
  CHECK (code IN ('PRINCIPAL', 'VICE_PRINCIPAL_CURRICULUM', 'VICE_PRINCIPAL_STUDENT_AFFAIRS', 'TREASURER'));

CREATE UNIQUE INDEX positions_code_active_key
  ON positions (code)
  WHERE deleted_at IS NULL;

UPDATE positions SET code = CASE lower(name)
    WHEN 'kepala madrasah' THEN 'PRINCIPAL'
    WHEN 'wakamad kurikulum' THEN 'VICE_PRINCIPAL_CURRICULUM'
    WHEN 'wakamad kesantrian' THEN 'VICE_PRINCIPAL_STUDENT_AFFAIRS'
    WHEN 'bendahara' THEN 'TREASURER'
  END
WHERE deleted_at IS NULL;
