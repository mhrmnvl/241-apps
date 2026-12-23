SELECT 'note' AS kind, 'username equals the email of another account' AS query, 'users' AS "table", u.id
FROM users u JOIN profiles p ON lower(p.email) = lower(u.identifier) AND p.user_id <> u.id
UNION ALL
SELECT 'note' AS kind, 'unknown password hash', 'users', id
FROM users WHERE password_hash IS NOT NULL AND password_hash !~ '^\$(2[aby]|argon2id)\$'
ORDER BY query, id;

WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (NOT (school_unit_id IS NOT NULL AND profile_id IS NOT NULL))' AS query, 'addresses' AS "table", row_id FROM (SELECT id::text AS row_id FROM "addresses" WHERE ((NOT (school_unit_id IS NOT NULL AND profile_id IS NOT NULL))) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (size_bytes >= 0)' AS query, 'files' AS "table", row_id FROM (SELECT id::text AS row_id FROM "files" WHERE ((size_bytes >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(email)) where email IS NOT NULL' AS query, 'profiles' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(email::text)) AS n FROM "profiles" WHERE email IS NOT NULL AND (lower(email::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(identifier))' AS query, 'users' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(identifier::text)) AS n FROM "users" WHERE (lower(identifier::text)) IS NOT NULL) x WHERE n > 1
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
