WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (child_order IS NULL OR child_order >= 1 AND child_order <= 30)' AS query, 'students' AS "table", row_id FROM (SELECT id::text AS row_id FROM "students" WHERE ((child_order IS NULL OR child_order >= 1 AND child_order <= 30)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sibling_count IS NULL OR sibling_count >= 0 AND sibling_count <= 30)' AS query, 'students' AS "table", row_id FROM (SELECT id::text AS row_id FROM "students" WHERE ((sibling_count IS NULL OR sibling_count >= 0 AND sibling_count <= 30)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (nis) where deleted_at IS NULL AND nis <> ''''' AS query, 'students' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY nis) AS n FROM "students" WHERE deleted_at IS NULL AND nis::text <> ''::text AND (nis) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (nisn) where deleted_at IS NULL AND nisn <> ''''' AS query, 'students' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY nisn) AS n FROM "students" WHERE deleted_at IS NULL AND nisn::text <> ''::text AND (nisn) IS NOT NULL) x WHERE n > 1
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
