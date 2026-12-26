use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::AgendaRecord;
use super::AgendaDbRow;
use crate::shared::visibility::ContentStatus;

pub(crate) async fn publish_agenda_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    status: ContentStatus,
    published_at: Timestamp,
    scheduled_at: Option<Timestamp>,
    now: Timestamp,
) -> Result<Option<AgendaRecord>, AppError> {
    let row: Option<AgendaDbRow> = sqlx::query_as(
        "UPDATE portal_agenda_entries
         SET status = $3,
             published_at = $4,
             scheduled_at = $5,
             version = version + 1,
             updated_at = $6
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, description, start_time, end_time, location, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at, deleted_at",
    )
    .bind(id)
    .bind(expected_version)
    .bind(status.as_str())
    .bind(jiff_sqlx::Timestamp::from(published_at))
    .bind((scheduled_at).map(jiff_sqlx::Timestamp::from))
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(&mut **tx)
    .await?;
    row.map(AgendaDbRow::into_record).transpose()
}

pub(crate) async fn unpublish_agenda_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    now: Timestamp,
) -> Result<Option<AgendaRecord>, AppError> {
    let row: Option<AgendaDbRow> = sqlx::query_as(
        "UPDATE portal_agenda_entries
         SET status = 'DRAFT',
             published_at = NULL,
             scheduled_at = NULL,
             version = version + 1,
             updated_at = $3
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, description, start_time, end_time, location, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at, deleted_at",
    )
    .bind(id)
    .bind(expected_version)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(&mut **tx)
    .await?;
    row.map(AgendaDbRow::into_record).transpose()
}

pub(crate) async fn archive_agenda_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    now: Timestamp,
) -> Result<Option<AgendaRecord>, AppError> {
    let row: Option<AgendaDbRow> = sqlx::query_as(
        "UPDATE portal_agenda_entries
         SET status = 'ARCHIVED',
             version = version + 1,
             updated_at = $3
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, description, start_time, end_time, location, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at, deleted_at",
    )
    .bind(id)
    .bind(expected_version)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(&mut **tx)
    .await?;
    row.map(AgendaDbRow::into_record).transpose()
}

pub(crate) async fn soft_delete_agenda_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: Timestamp,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_agenda_entries
         SET deleted_at = $2, updated_at = $2
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(&mut **tx)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn lock_agenda_deleted_state_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<Option<Timestamp>>, AppError> {
    let row: Option<(Option<jiff_sqlx::Timestamp>,)> =
        sqlx::query_as("SELECT deleted_at FROM portal_agenda_entries WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(row.map(|(deleted_at,)| deleted_at.map(jiff_sqlx::Timestamp::to_jiff)))
}

pub(crate) async fn restore_agenda_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: Timestamp,
) -> Result<AgendaRecord, AppError> {
    let row: AgendaDbRow = sqlx::query_as(
        "UPDATE portal_agenda_entries
         SET deleted_at = NULL,
             version = version + 1,
             updated_at = $2
         WHERE id = $1
         RETURNING id, title, slug, description, start_time, end_time, location, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at, deleted_at",
    )
    .bind(id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_one(&mut **tx)
    .await?;
    row.into_record()
}

pub(crate) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: Timestamp,
) -> Result<u64, AppError> {
    let res = sqlx::query(
        "UPDATE portal_agenda_entries
         SET status = 'PUBLISHED'
         WHERE deleted_at IS NULL
           AND status = 'SCHEDULED'
           AND published_at IS NOT NULL
           AND published_at <= $1",
    )
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}
