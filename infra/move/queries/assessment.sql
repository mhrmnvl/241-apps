WITH report AS (
  SELECT id, rapor_snapshot AS s,
         CASE WHEN jsonb_typeof(rapor_snapshot -> 'subjects') = 'array' THEN rapor_snapshot -> 'subjects' ELSE '[]' END AS subjects,
         CASE WHEN jsonb_typeof(rapor_snapshot -> 'cocurriculars') = 'array' THEN rapor_snapshot -> 'cocurriculars' ELSE '[]' END AS cocurriculars
  FROM report_cards
  WHERE deleted_at IS NULL AND is_published AND rapor_snapshot IS NOT NULL
), found AS (
  SELECT 'unreadable' AS kind, 'stored report' AS query, 'report_cards' AS "table", id FROM report
  WHERE NOT s ?& ARRAY['isDraft','unscoredSubjects','enrollmentId','studentName','studentNis','className','classCode',
                       'semesterLabel','semesterName','academicYearName','subjects','total','classSize',
                       'extracurriculars','personality','absence']
     OR jsonb_typeof(s -> 'subjects') <> 'array'
     OR EXISTS (SELECT 1 FROM jsonb_array_elements(subjects) e
                WHERE NOT e ?& ARRAY['number','subject']
                   OR NOT (e -> 'subject') ?& ARRAY['subjectId','name','score','letter','predicateLabel','words']
                   OR (e -> 'subject' ->> 'letter') NOT IN ('A','B','C','D'))
     OR EXISTS (SELECT 1 FROM jsonb_array_elements(cocurriculars) e
                WHERE NOT e ?& ARRAY['dimension','level','predicate','description']
                   OR (e ->> 'level') NOT IN ('SB','B','C','K'))
  UNION ALL
  SELECT 'unreadable' AS kind, 'submitted scores', 'score_submissions', id FROM score_submissions
  WHERE EXISTS (SELECT 1 FROM jsonb_array_elements(rows) r
                WHERE NOT r ?& ARRAY['enrollmentId','assessmentItemId','adjusted','item']
                   OR NOT (r -> 'item') ?& ARRAY['name','type','weight','maxScore','isFinalOverride'])
     OR EXISTS (SELECT 1 FROM jsonb_array_elements(weights) w WHERE NOT w ?& ARRAY['type','weight'])
)
SELECT kind, query, "table", id FROM found ORDER BY query, id;

WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (kktp IS NULL OR kktp >= 0 AND kktp <= 100)' AS query, 'assessment_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "assessment_items" WHERE ((kktp IS NULL OR kktp >= 0 AND kktp <= 100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (max_score > 0 precision)' AS query, 'assessment_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "assessment_items" WHERE ((max_score > 0::double precision)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (weight > 0 precision)' AS query, 'assessment_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "assessment_items" WHERE ((weight > 0::double precision)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (weight >= 0 precision AND weight <= 100 precision)' AS query, 'assessment_weights' AS "table", row_id FROM (SELECT id::text AS row_id FROM "assessment_weights" WHERE ((weight >= 0::double precision AND weight <= 100::double precision)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (enrollment_id, date, schedule_id)' AS query, 'attendances' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY enrollment_id, date, schedule_id) AS n FROM "attendances" WHERE true) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'activity_id exists in cocurricular_activities' AS query, 'cocurricular_scores' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cocurricular_scores" WHERE "activity_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "cocurricular_activities" p WHERE p."id" = "cocurricular_scores"."activity_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (level = ANY (ARRAY[''SB'', ''B'', ''C'', ''K'']))' AS query, 'cocurricular_scores' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cocurricular_scores" WHERE ((level::text = ANY (ARRAY['SB'::character varying, 'B'::character varying, 'C'::character varying, 'K'::character varying]::text[]))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (grade IS NULL OR (grade = ANY (ARRAY[''A'', ''B'', ''C'', ''D''])))' AS query, 'extracurricular_scores' AS "table", row_id FROM (SELECT id::text AS row_id FROM "extracurricular_scores" WHERE ((grade IS NULL OR (grade::text = ANY (ARRAY['A'::character varying, 'B'::character varying, 'C'::character varying, 'D'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (absent_days IS NULL OR absent_days >= 0)' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((absent_days IS NULL OR absent_days >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (cleanliness IS NULL OR (cleanliness = ANY (ARRAY[''A'', ''B'', ''C'', ''D''])))' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((cleanliness IS NULL OR (cleanliness::text = ANY (ARRAY['A'::character varying, 'B'::character varying, 'C'::character varying, 'D'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (diligence IS NULL OR (diligence = ANY (ARRAY[''A'', ''B'', ''C'', ''D''])))' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((diligence IS NULL OR (diligence::text = ANY (ARRAY['A'::character varying, 'B'::character varying, 'C'::character varying, 'D'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (discipline IS NULL OR (discipline = ANY (ARRAY[''A'', ''B'', ''C'', ''D''])))' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((discipline IS NULL OR (discipline::text = ANY (ARRAY['A'::character varying, 'B'::character varying, 'C'::character varying, 'D'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (excused_days IS NULL OR excused_days >= 0)' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((excused_days IS NULL OR excused_days >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (moral_conduct IS NULL OR (moral_conduct = ANY (ARRAY[''A'', ''B'', ''C'', ''D''])))' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((moral_conduct IS NULL OR (moral_conduct::text = ANY (ARRAY['A'::character varying, 'B'::character varying, 'C'::character varying, 'D'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (neatness IS NULL OR (neatness = ANY (ARRAY[''A'', ''B'', ''C'', ''D''])))' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((neatness IS NULL OR (neatness::text = ANY (ARRAY['A'::character varying, 'B'::character varying, 'C'::character varying, 'D'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (promotion_status IS NULL OR (promotion_status = ANY (ARRAY[''PROMOTED'', ''RETAINED''])))' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((promotion_status IS NULL OR (promotion_status::text = ANY (ARRAY['PROMOTED'::character varying, 'RETAINED'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sick_days IS NULL OR sick_days >= 0)' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((sick_days IS NULL OR sick_days >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (worship_conduct IS NULL OR (worship_conduct = ANY (ARRAY[''A'', ''B'', ''C'', ''D''])))' AS query, 'homeroom_records' AS "table", row_id FROM (SELECT id::text AS row_id FROM "homeroom_records" WHERE ((worship_conduct IS NULL OR (worship_conduct::text = ANY (ARRAY['A'::character varying, 'B'::character varying, 'C'::character varying, 'D'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (status = ANY (ARRAY[''SUCCESS'', ''FAILED'', ''SKIPPED'']))' AS query, 'rdm_pushes' AS "table", row_id FROM (SELECT id::text AS row_id FROM "rdm_pushes" WHERE ((status::text = ANY (ARRAY['SUCCESS'::character varying, 'FAILED'::character varying, 'SKIPPED'::character varying]::text[]))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (step IS NULL OR (step = ANY (ARRAY[''login'', ''classes'', ''template'', ''import'', ''rows'', ''send'', ''cancel'', ''weights'', ''snapshot'', ''match'', ''compare''])))' AS query, 'rdm_pushes' AS "table", row_id FROM (SELECT id::text AS row_id FROM "rdm_pushes" WHERE ((step IS NULL OR (step::text = ANY (ARRAY['login'::character varying, 'classes'::character varying, 'template'::character varying, 'import'::character varying, 'rows'::character varying, 'send'::character varying, 'cancel'::character varying, 'weights'::character varying, 'snapshot'::character varying, 'match'::character varying, 'compare'::character varying]::text[])))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'sumatif_types is NOT NULL' AS query, 'rdm_settings' AS "table", row_id FROM (SELECT id::text AS row_id FROM "rdm_settings" WHERE "sumatif_types" IS NULL) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (id = 1)' AS query, 'rdm_settings' AS "table", row_id FROM (SELECT id::text AS row_id FROM "rdm_settings" WHERE ((id = 1)) IS FALSE) x
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
