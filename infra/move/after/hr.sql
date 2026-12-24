UPDATE positions SET code = CASE lower(name)
    WHEN 'kepala madrasah' THEN 'PRINCIPAL'
    WHEN 'wakamad kurikulum' THEN 'VICE_PRINCIPAL_CURRICULUM'
    WHEN 'wakamad kesantrian' THEN 'VICE_PRINCIPAL_STUDENT_AFFAIRS'
    WHEN 'bendahara' THEN 'TREASURER'
  END
WHERE deleted_at IS NULL;
