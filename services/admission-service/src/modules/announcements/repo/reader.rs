use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::{AnnouncementDbRow, BASE_SELECT};
use crate::modules::announcements::domain::AnnouncementRow;
use crate::shared::http_utils::escape_like;

pub(in crate::modules::announcements) async fn find_all_paginated(
    pool: &PgPool,
    offset: i64,
    limit: i64,
    search: Option<&str>,
    wave_id: Option<Uuid>,
    is_published: Option<bool>,
) -> Result<(Vec<AnnouncementRow>, i64), AppError> {
    let pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", escape_like(s)));

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM admission_announcements a \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::bool IS NULL OR a.is_published = $2) \
           AND ($3::text IS NULL OR a.title ILIKE $3 ESCAPE '\\' OR a.content ILIKE $3 ESCAPE '\\')",
    )
    .bind(wave_id)
    .bind(is_published)
    .bind(pattern.as_deref())
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{BASE_SELECT} \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::bool IS NULL OR a.is_published = $2) \
           AND ($3::text IS NULL OR a.title ILIKE $3 ESCAPE '\\' OR a.content ILIKE $3 ESCAPE '\\') \
         ORDER BY a.created_at DESC, a.id ASC \
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<AnnouncementDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(wave_id)
        .bind(is_published)
        .bind(pattern.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    Ok((rows.into_iter().map(AnnouncementRow::from).collect(), total))
}

pub(in crate::modules::announcements) async fn find_published_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<AnnouncementRow>, AppError> {
    let user_wave_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT wave_id FROM admission_applications WHERE user_id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let sql = format!(
        "{BASE_SELECT} \
         WHERE a.is_published = true AND a.deleted_at IS NULL \
           AND (a.wave_id IS NULL OR ($1::uuid IS NOT NULL AND a.wave_id = $1)) \
         ORDER BY a.published_at DESC NULLS LAST, a.id ASC \
         LIMIT 20"
    );
    let rows: Vec<AnnouncementDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_wave_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(AnnouncementRow::from).collect())
}

pub(in crate::modules::announcements) async fn find_active_by_id<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<AnnouncementRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("{BASE_SELECT} WHERE a.id = $1 AND a.deleted_at IS NULL");
    let row: Option<AnnouncementDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    Ok(row.map(AnnouncementRow::from))
}

pub(in crate::modules::announcements) async fn wave_exists(
    pool: &PgPool,
    wave_id: Uuid,
) -> Result<bool, AppError> {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM admission_waves WHERE id = $1 AND deleted_at IS NULL")
            .bind(wave_id)
            .fetch_optional(pool)
            .await?;
    Ok(found.is_some())
}
