use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::PostRecord;
use super::{PostDbRow, SELECT_POST_JOIN_CATEGORY, map_post_records};
use crate::modules::taxonomy::PostTagRefDto;
use crate::shared::visibility::{ContentStatus, PostType};

pub(crate) struct AdminPostFilter<'a> {
    pub post_type: Option<PostType>,
    pub status: Option<ContentStatus>,
    pub category_id: Option<Uuid>,
    pub search_pattern: Option<&'a str>,
    pub include_deleted: bool,
}

#[derive(FromRow)]
struct PostTagJoinRow {
    post_id: Uuid,
    id: Uuid,
    name: String,
    slug: String,
}

async fn count_admin_posts(pool: &PgPool, filter: &AdminPostFilter<'_>) -> Result<i64, AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM portal_posts p
         WHERE ($1::boolean OR p.deleted_at IS NULL)
           AND ($2::varchar IS NULL OR p.type = $2)
           AND ($3::varchar IS NULL OR p.status = $3)
           AND ($4::uuid IS NULL OR p.category_id = $4)
           AND ($5::text IS NULL OR p.title ILIKE $5 ESCAPE '\\' OR p.summary ILIKE $5 ESCAPE '\\')",
    )
    .bind(filter.include_deleted)
    .bind(filter.post_type.map(PostType::as_str))
    .bind(filter.status.map(ContentStatus::as_str))
    .bind(filter.category_id)
    .bind(filter.search_pattern)
    .fetch_one(pool)
    .await?;
    Ok(total)
}

pub(crate) async fn find_admin_posts(
    pool: &PgPool,
    filter: &AdminPostFilter<'_>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<PostRecord>, i64), AppError> {
    let total = count_admin_posts(pool, filter).await?;
    let list_sql = format!(
        "{SELECT_POST_JOIN_CATEGORY}
         WHERE ($1::boolean OR p.deleted_at IS NULL)
           AND ($2::varchar IS NULL OR p.type = $2)
           AND ($3::varchar IS NULL OR p.status = $3)
           AND ($4::uuid IS NULL OR p.category_id = $4)
           AND ($5::text IS NULL OR p.title ILIKE $5 ESCAPE '\\' OR p.summary ILIKE $5 ESCAPE '\\')
         ORDER BY p.updated_at DESC, p.id ASC
         LIMIT $6 OFFSET $7"
    );
    let rows: Vec<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.include_deleted)
        .bind(filter.post_type.map(PostType::as_str))
        .bind(filter.status.map(ContentStatus::as_str))
        .bind(filter.category_id)
        .bind(filter.search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    Ok((map_post_records(rows)?, total))
}

pub(crate) async fn find_active_post_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<PostRecord>, AppError> {
    let sql = format!("{SELECT_POST_JOIN_CATEGORY} WHERE p.id = $1 AND p.deleted_at IS NULL");
    let row: Option<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(PostDbRow::into_record).transpose()
}

pub(crate) async fn find_tags_by_post_ids(
    pool: &PgPool,
    post_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<PostTagRefDto>>, AppError> {
    let mut map: HashMap<Uuid, Vec<PostTagRefDto>> = HashMap::new();
    if post_ids.is_empty() {
        return Ok(map);
    }
    let rows: Vec<PostTagJoinRow> = sqlx::query_as(
        "SELECT pt.post_id, t.id, t.name, t.slug
         FROM portal_post_tags pt
         INNER JOIN portal_tags t ON t.id = pt.tag_id
         WHERE pt.post_id = ANY($1)
         ORDER BY t.name ASC, t.id ASC",
    )
    .bind(post_ids)
    .fetch_all(pool)
    .await?;

    for row in rows {
        map.entry(row.post_id).or_default().push(PostTagRefDto {
            id: row.id,
            name: row.name,
            slug: row.slug,
        });
    }
    Ok(map)
}
