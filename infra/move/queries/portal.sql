WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (size_bytes > 0)' AS query, 'files' AS "table", row_id FROM (SELECT id::text AS row_id FROM "files" WHERE ((size_bytes > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (end_time > start_time)' AS query, 'portal_agenda_entries' AS "table", row_id FROM (SELECT id::text AS row_id FROM "portal_agenda_entries" WHERE ((end_time > start_time)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (item_count >= 1 AND item_count <= 12)' AS query, 'portal_homepage_sections' AS "table", row_id FROM (SELECT id::text AS row_id FROM "portal_homepage_sections" WHERE ((item_count >= 1 AND item_count <= 12)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'agenda_id exists in portal_agenda_entries' AS query, 'portal_media_usages' AS "table", row_id FROM (SELECT id::text AS row_id FROM "portal_media_usages" WHERE "agenda_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "portal_agenda_entries" p WHERE p."id" = "portal_media_usages"."agenda_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'album_id exists in portal_gallery_albums' AS query, 'portal_media_usages' AS "table", row_id FROM (SELECT id::text AS row_id FROM "portal_media_usages" WHERE "album_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "portal_gallery_albums" p WHERE p."id" = "portal_media_usages"."album_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (( CASE WHEN post_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN agenda_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN album_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN page_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN profile_id IS NOT NULL THEN 1 ELSE 0 END) = 1)' AS query, 'portal_media_usages' AS "table", row_id FROM (SELECT id::text AS row_id FROM "portal_media_usages" WHERE ((( CASE WHEN post_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN agenda_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN album_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN page_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN profile_id IS NOT NULL THEN 1 ELSE 0 END) = 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'page_id exists in portal_pages' AS query, 'portal_media_usages' AS "table", row_id FROM (SELECT id::text AS row_id FROM "portal_media_usages" WHERE "page_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "portal_pages" p WHERE p."id" = "portal_media_usages"."page_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (( CASE WHEN page_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN route_key IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN external_url IS NOT NULL THEN 1 ELSE 0 END) = 1)' AS query, 'portal_nav_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "portal_nav_items" WHERE ((( CASE WHEN page_id IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN route_key IS NOT NULL THEN 1 ELSE 0 END + CASE WHEN external_url IS NOT NULL THEN 1 ELSE 0 END) = 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (slug) where deleted_at IS NULL' AS query, 'portal_post_categories' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY slug) AS n FROM "portal_post_categories" WHERE deleted_at IS NULL AND (slug) IS NOT NULL) x WHERE n > 1
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
