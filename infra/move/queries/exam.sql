WITH found AS (
  SELECT 'unreadable' AS kind, 'question content (' || q.type || ')' AS query, 'question_versions' AS "table", v.id
  FROM question_versions v JOIN questions q ON q.id = v.question_id
  WHERE CASE
    WHEN q.type IN ('MULTIPLE_CHOICE','MULTIPLE_RESPONSE') THEN
      NOT v.content ?& ARRAY['choices','answer'] OR (v.content - ARRAY['choices','answer']) <> '{}'
      OR ((v.content -> 'answer') - CASE WHEN q.type = 'MULTIPLE_CHOICE' THEN 'key' ELSE 'keys' END) IS DISTINCT FROM '{}'
    WHEN q.type = 'TRUE_FALSE' THEN
      (v.content - 'answer') <> '{}' OR jsonb_typeof(v.content #> '{answer,value}') IS DISTINCT FROM 'boolean'
      OR ((v.content -> 'answer') - 'value') IS DISTINCT FROM '{}'
    WHEN q.type = 'SHORT_ANSWER' THEN
      (v.content - 'answer') <> '{}'
      OR (v.content -> 'answer' ?& ARRAY['accepted','ignoreCase','ignoreHarakat']) IS NOT TRUE
      OR ((v.content -> 'answer') - ARRAY['accepted','ignoreCase','ignoreHarakat']) <> '{}'
    ELSE (v.content - 'guideHtml') <> '{}'
  END
  UNION ALL
  SELECT 'unreadable' AS kind, 'answer', 'exam_answers', id FROM exam_answers WHERE NOT answer ?| ARRAY['key','keys','value','text']
)
SELECT kind, query, "table", id FROM found ORDER BY query, id;

WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (name = ANY (ARRAY[''DAILY'', ''ASSIGNMENT'', ''MIDTERM'', ''FINAL'']))' AS query, 'exam_policy_presets' AS "table", row_id FROM (SELECT id::text AS row_id FROM "exam_policy_presets" WHERE ((name::text = ANY (ARRAY['DAILY'::character varying, 'ASSIGNMENT'::character varying, 'MIDTERM'::character varying, 'FINAL'::character varying]::text[]))) IS FALSE) x
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
