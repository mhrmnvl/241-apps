use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::AgendaRecord;
use super::AgendaDbRow;
use crate::shared::unique_slug::map_slug_conflict;

pub(crate) struct InsertAgendaParams<'a> {
    pub title: &'a str,
    pub slug: &'a str,
    pub description: &'a str,
    pub start_time: Timestamp,
    pub end_time: Timestamp,
    pub location: &'a str,
    pub cover_file_id: Option<Uuid>,
    pub author_id: Uuid,
}

pub(crate) struct UpdateAgendaParams<'a> {
    pub id: Uuid,
    pub expected_version: i32,
    pub title: &'a str,
    pub slug: &'a str,
    pub description: &'a str,
    pub start_time: Timestamp,
    pub end_time: Timestamp,
    pub location: &'a str,
    pub cover_file_id: Option<Uuid>,
    pub now: Timestamp,
}

pub(crate) async fn insert_agenda_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertAgendaParams<'_>,
) -> Result<AgendaRecord, AppError> {
    let row: AgendaDbRow = sqlx::query_as(
        "INSERT INTO portal_agenda_entries
           (title, slug, description, start_time, end_time, location, cover_file_id, status, author_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'DRAFT', $8)
         RETURNING id, title, slug, description, start_time, end_time, location, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at, deleted_at",
    )
    .bind(params.title)
    .bind(params.slug)
    .bind(params.description)
    .bind(jiff_sqlx::Timestamp::from(params.start_time))
    .bind(jiff_sqlx::Timestamp::from(params.end_time))
    .bind(params.location)
    .bind(params.cover_file_id)
    .bind(params.author_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    row.into_record()
}

pub(crate) async fn update_agenda_fields_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: UpdateAgendaParams<'_>,
) -> Result<Option<AgendaRecord>, AppError> {
    let row: Option<AgendaDbRow> = sqlx::query_as(
        "UPDATE portal_agenda_entries
         SET title = $3,
             slug = $4,
             description = $5,
             start_time = $6,
             end_time = $7,
             location = $8,
             cover_file_id = $9,
             version = version + 1,
             updated_at = $10
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, description, start_time, end_time, location, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at, deleted_at",
    )
    .bind(params.id)
    .bind(params.expected_version)
    .bind(params.title)
    .bind(params.slug)
    .bind(params.description)
    .bind(jiff_sqlx::Timestamp::from(params.start_time))
    .bind(jiff_sqlx::Timestamp::from(params.end_time))
    .bind(params.location)
    .bind(params.cover_file_id)
    .bind(jiff_sqlx::Timestamp::from(params.now))
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    row.map(AgendaDbRow::into_record).transpose()
}
