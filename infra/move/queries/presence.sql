WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (month >= 1 AND month <= 12)' AS query, 'attendance_periods' AS "table", row_id FROM (SELECT id::text AS row_id FROM "attendance_periods" WHERE ((month >= 1 AND month <= 12)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (year >= 2000 AND year <= 2100)' AS query, 'attendance_periods' AS "table", row_id FROM (SELECT id::text AS row_id FROM "attendance_periods" WHERE ((year >= 2000 AND year <= 2100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (early_leave_minutes >= 0)' AS query, 'daily_presences' AS "table", row_id FROM (SELECT id::text AS row_id FROM "daily_presences" WHERE ((early_leave_minutes >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (late_minutes >= 0)' AS query, 'daily_presences' AS "table", row_id FROM (SELECT id::text AS row_id FROM "daily_presences" WHERE ((late_minutes >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (quota >= 0)' AS query, 'leave_balances' AS "table", row_id FROM (SELECT id::text AS row_id FROM "leave_balances" WHERE ((quota >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (year >= 2000 AND year <= 2100)' AS query, 'leave_balances' AS "table", row_id FROM (SELECT id::text AS row_id FROM "leave_balances" WHERE ((year >= 2000 AND year <= 2100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (end_date >= start_date)' AS query, 'leave_requests' AS "table", row_id FROM (SELECT id::text AS row_id FROM "leave_requests" WHERE ((end_date >= start_date)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (working_day_count > 0)' AS query, 'leave_requests' AS "table", row_id FROM (SELECT id::text AS row_id FROM "leave_requests" WHERE ((working_day_count > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (annual_quota IS NULL OR annual_quota >= 1 AND annual_quota <= 365)' AS query, 'leave_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "leave_types" WHERE ((annual_quota IS NULL OR annual_quota >= 1 AND annual_quota <= 365)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (consumes_quota = true AND annual_quota IS NOT NULL OR consumes_quota = false AND annual_quota IS NULL)' AS query, 'leave_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "leave_types" WHERE ((consumes_quota = true AND annual_quota IS NOT NULL OR consumes_quota = false AND annual_quota IS NULL)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (code) where deleted_at IS NULL' AS query, 'leave_types' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY code) AS n FROM "leave_types" WHERE deleted_at IS NULL AND (code) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (field = ANY (ARRAY[''checkInAt'', ''checkOutAt'', ''status'', ''note'']))' AS query, 'presence_corrections' AS "table", row_id FROM (SELECT id::text AS row_id FROM "presence_corrections" WHERE ((field::text = ANY (ARRAY['checkInAt'::character varying, 'checkOutAt'::character varying, 'status'::character varying, 'note'::character varying]::text[]))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (token_hash) where deleted_at IS NULL' AS query, 'presence_devices' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY token_hash) AS n FROM "presence_devices" WHERE deleted_at IS NULL AND (token_hash) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (effective_to IS NULL OR effective_to >= effective_from)' AS query, 'work_pattern_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "work_pattern_assignments" WHERE ((effective_to IS NULL OR effective_to >= effective_from)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (weekday >= 0 AND weekday <= 6)' AS query, 'work_pattern_days' AS "table", row_id FROM (SELECT id::text AS row_id FROM "work_pattern_days" WHERE ((weekday >= 0 AND weekday <= 6)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (grace_minutes >= 0 AND grace_minutes <= 120)' AS query, 'work_patterns' AS "table", row_id FROM (SELECT id::text AS row_id FROM "work_patterns" WHERE ((grace_minutes >= 0 AND grace_minutes <= 120)) IS FALSE) x
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
