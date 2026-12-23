WITH generated AS (
  SELECT 'rejected' AS kind, 'unique (enrolled_student_id) where enrolled_student_id IS NOT NULL' AS query, 'admission_applications' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY enrolled_student_id) AS n FROM "admission_applications" WHERE enrolled_student_id IS NOT NULL AND (enrolled_student_id) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (nis) where nis IS NOT NULL' AS query, 'admission_applications' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY nis) AS n FROM "admission_applications" WHERE nis IS NOT NULL AND (nis) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (requirement = ''LATER'' AND late_due_months IS NOT NULL OR requirement <> ''LATER'' AND late_due_months IS NULL)' AS query, 'admission_document_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_document_types" WHERE ((requirement::text = 'LATER'::text AND late_due_months IS NOT NULL OR requirement::text <> 'LATER'::text AND late_due_months IS NULL)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (late_due_months IS NULL OR late_due_months >= 1 AND late_due_months <= 12)' AS query, 'admission_document_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_document_types" WHERE ((late_due_months IS NULL OR late_due_months >= 1 AND late_due_months <= 12)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (is_required = (requirement = ''REQUIRED''))' AS query, 'admission_document_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_document_types" WHERE ((is_required = (requirement::text = 'REQUIRED'::text))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (size_bytes > 0)' AS query, 'admission_downloads' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_downloads" WHERE ((size_bytes > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (height > 0)' AS query, 'admission_landing_images' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_landing_images" WHERE ((height > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (size_bytes > 0)' AS query, 'admission_landing_images' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_landing_images" WHERE ((size_bytes > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (width > 0)' AS query, 'admission_landing_images' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_landing_images" WHERE ((width > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (key = ANY (ARRAY[''hero'', ''life'', ''info'', ''steps'', ''faq'', ''stories'', ''closing'']))' AS query, 'admission_landing_sections' AS "table", row_id FROM (SELECT ctid::text AS row_id FROM "admission_landing_sections" WHERE ((key::text = ANY (ARRAY['hero'::character varying, 'life'::character varying, 'info'::character varying, 'steps'::character varying, 'faq'::character varying, 'stories'::character varying, 'closing'::character varying]::text[]))) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'admission_payments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_payments" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount >= 0)' AS query, 'admission_payments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_payments" WHERE ((amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'admission_scholarships' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_scholarships" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount IS NULL OR amount >= 0)' AS query, 'admission_scholarships' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_scholarships" WHERE ((amount IS NULL OR amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'registration_fee is a whole number' AS query, 'admission_waves' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_waves" WHERE "registration_fee" <> trunc("registration_fee")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (end_date > start_date)' AS query, 'admission_waves' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_waves" WHERE ((end_date > start_date)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (last_registration_seq >= 0)' AS query, 'admission_waves' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_waves" WHERE ((last_registration_seq >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (quota > 0)' AS query, 'admission_waves' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_waves" WHERE ((quota > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (registration_fee >= 0)' AS query, 'admission_waves' AS "table", row_id FROM (SELECT id::text AS row_id FROM "admission_waves" WHERE ((registration_fee >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (size_bytes > 0)' AS query, 'files' AS "table", row_id FROM (SELECT id::text AS row_id FROM "files" WHERE ((size_bytes > 0)) IS FALSE) x
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
