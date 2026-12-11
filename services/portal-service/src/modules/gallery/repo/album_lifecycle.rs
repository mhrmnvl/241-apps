use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::AlbumRecord;
use super::AlbumDbRow;
use crate::shared::visibility::ContentStatus;

pub(crate) async fn publish_album_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    status: ContentStatus,
    published_at: DateTime<Utc>,
    scheduled_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<Option<AlbumRecord>, AppError> {
    let row: Option<AlbumDbRow> = sqlx::query_as(
        "UPDATE portal_gallery_albums
         SET status = $3,
             published_at = $4,
             scheduled_at = $5,
             version = version + 1,
             updated_at = $6
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, description, event_date, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at",
    )
    .bind(id)
    .bind(expected_version)
    .bind(status.as_str())
    .bind(published_at)
    .bind(scheduled_at)
    .bind(now)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(AlbumDbRow::into_record).transpose()
}

pub(crate) async fn unpublish_album_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    now: DateTime<Utc>,
) -> Result<Option<AlbumRecord>, AppError> {
    let row: Option<AlbumDbRow> = sqlx::query_as(
        "UPDATE portal_gallery_albums
         SET status = 'DRAFT',
             published_at = NULL,
             scheduled_at = NULL,
             version = version + 1,
             updated_at = $3
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, description, event_date, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at",
    )
    .bind(id)
    .bind(expected_version)
    .bind(now)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(AlbumDbRow::into_record).transpose()
}

pub(crate) async fn soft_delete_album_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_gallery_albums
         SET deleted_at = $2, updated_at = $2
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> Result<u64, AppError> {
    let res = sqlx::query(
        "UPDATE portal_gallery_albums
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
