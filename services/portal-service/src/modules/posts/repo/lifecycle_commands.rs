use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::shared::visibility::ContentStatus;

pub(crate) async fn update_post_publish_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    status: ContentStatus,
    published_at: DateTime<Utc>,
    scheduled_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_posts
         SET status = $3,
             published_at = $4,
             scheduled_at = $5,
             version = version + 1,
             updated_at = $6
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(expected_version)
    .bind(status.as_str())
    .bind(published_at)
    .bind(scheduled_at)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn update_post_unpublish_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    now: DateTime<Utc>,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_posts
         SET status = 'DRAFT',
             published_at = NULL,
             scheduled_at = NULL,
             version = version + 1,
             updated_at = $3
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(expected_version)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn update_post_archive_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    now: DateTime<Utc>,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_posts
         SET status = 'ARCHIVED',
             version = version + 1,
             updated_at = $3
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(expected_version)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn update_post_pin_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    pinned_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_posts
         SET pinned_at = $3,
             version = version + 1,
             updated_at = $4
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(expected_version)
    .bind(pinned_at)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn soft_delete_post_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<(String, String, String)>, AppError> {
    let row: Option<(String, String, String)> = sqlx::query_as(
        "UPDATE portal_posts
         SET deleted_at = $2, updated_at = $2
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING type, title, slug",
    )
    .bind(id)
    .bind(now)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row)
}

pub(crate) async fn lock_post_deleted_state_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<Option<DateTime<Utc>>>, AppError> {
    let row: Option<(Option<DateTime<Utc>>,)> =
        sqlx::query_as("SELECT deleted_at FROM portal_posts WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(row.map(|(deleted_at,)| deleted_at))
}

pub(crate) async fn restore_post_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE portal_posts
         SET deleted_at = NULL, version = version + 1, updated_at = $2
         WHERE id = $1",
    )
    .bind(id)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> Result<u64, AppError> {
    let res = sqlx::query(
        "UPDATE portal_posts
         SET status = 'PUBLISHED'
         WHERE deleted_at IS NULL
           AND status = 'SCHEDULED'
           AND published_at IS NOT NULL
           AND published_at <= $1",
    )
    .bind(now)
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}
