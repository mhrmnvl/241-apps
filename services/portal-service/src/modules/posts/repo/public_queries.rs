use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{AnnouncementScope, PostRecord};
use super::{PostDbRow, SELECT_POST_JOIN_CATEGORY, VISIBLE_WHERE, map_post_records};
use crate::shared::visibility::PostType;

pub(crate) struct PublicPostFilter<'a> {
    pub post_type: PostType,
    pub category_slug: Option<&'a str>,
    pub tag_slug: Option<&'a str>,
    pub scope: AnnouncementScope,
    pub search_pattern: Option<&'a str>,
}

const PUBLIC_FILTER_PREDICATES: &str = "AND p.type = $2
   AND ($3::text IS NULL OR (c.id IS NOT NULL AND c.is_active = TRUE AND c.slug = $3))
   AND ($4::text IS NULL OR EXISTS (
     SELECT 1
     FROM portal_post_tags pt
     INNER JOIN portal_tags t ON t.id = pt.tag_id
     WHERE pt.post_id = p.id AND t.slug = $4
   ))
   AND (p.type <> 'PENGUMUMAN' OR (
     ($5 = 'active' AND (p.expires_at IS NULL OR p.expires_at > $1))
     OR ($5 = 'archive' AND p.expires_at IS NOT NULL AND p.expires_at <= $1)
   ))
   AND ($6::text IS NULL OR p.title ILIKE $6 ESCAPE '\\' OR p.summary ILIKE $6 ESCAPE '\\')";

async fn count_public_posts(
    pool: &PgPool,
    filter: &PublicPostFilter<'_>,
    now: Timestamp,
) -> Result<i64, AppError> {
    let sql = format!(
        "SELECT COUNT(*)
         FROM portal_posts p
         LEFT JOIN portal_post_categories c
           ON c.id = p.category_id
          AND c.deleted_at IS NULL
         WHERE {VISIBLE_WHERE}
         {PUBLIC_FILTER_PREDICATES}"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(filter.post_type.as_str())
        .bind(filter.category_slug)
        .bind(filter.tag_slug)
        .bind(filter.scope.as_str())
        .bind(filter.search_pattern)
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(crate) async fn find_public_posts(
    pool: &PgPool,
    filter: &PublicPostFilter<'_>,
    now: Timestamp,
    limit: i64,
    offset: i64,
) -> Result<(Vec<PostRecord>, i64), AppError> {
    let total = count_public_posts(pool, filter, now).await?;
    let sql = format!(
        "{SELECT_POST_JOIN_CATEGORY}
         WHERE {VISIBLE_WHERE}
         {PUBLIC_FILTER_PREDICATES}
         ORDER BY p.pinned_at DESC NULLS LAST, p.published_at DESC, p.id ASC
         LIMIT $7 OFFSET $8"
    );
    let rows: Vec<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(filter.post_type.as_str())
        .bind(filter.category_slug)
        .bind(filter.tag_slug)
        .bind(filter.scope.as_str())
        .bind(filter.search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    Ok((map_post_records(rows)?, total))
}

pub(crate) async fn find_public_post_by_slug(
    pool: &PgPool,
    post_type: PostType,
    slug: &str,
    now: Timestamp,
) -> Result<Option<PostRecord>, AppError> {
    let sql = format!(
        "{SELECT_POST_JOIN_CATEGORY} WHERE {VISIBLE_WHERE} AND p.type = $2 AND p.slug = $3"
    );
    let row: Option<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(post_type.as_str())
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    row.map(PostDbRow::into_record).transpose()
}

pub(crate) async fn find_related_public_posts(
    pool: &PgPool,
    post_type: PostType,
    anchor_id: Uuid,
    category_id: Option<Uuid>,
    now: Timestamp,
) -> Result<Vec<PostRecord>, AppError> {
    let sql = format!(
        "{SELECT_POST_JOIN_CATEGORY}
         WHERE {VISIBLE_WHERE}
           AND p.type = $2
           AND p.id <> $3
         ORDER BY
           CASE WHEN $4::uuid IS NOT NULL AND p.category_id = $4 THEN 0 ELSE 1 END ASC,
           p.published_at DESC,
           p.id ASC
         LIMIT 4"
    );
    let rows: Vec<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(post_type.as_str())
        .bind(anchor_id)
        .bind(category_id)
        .fetch_all(pool)
        .await?;
    map_post_records(rows)
}
