pub(crate) mod commands;
pub(crate) mod lifecycle_commands;
pub(crate) mod public;
pub(crate) mod queries;
pub(crate) mod slugs;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::AgendaRecord;
use crate::shared::visibility::ContentStatus;

pub(super) const SELECT_AGENDA_COLUMNS: &str = "
   a.id,
   a.title,
   a.slug,
   a.description,
   a.start_time,
   a.end_time,
   a.location,
   a.cover_file_id,
   a.status,
   a.published_at,
   a.scheduled_at,
   a.author_id,
   a.version,
   a.created_at,
   a.updated_at ";

pub(super) const VISIBLE_WHERE: &str = "a.deleted_at IS NULL
  AND a.status IN ('SCHEDULED', 'PUBLISHED')
  AND a.published_at IS NOT NULL
  AND a.published_at <= $1";

#[derive(FromRow)]
pub(super) struct AgendaDbRow {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub start_time: jiff_sqlx::Timestamp,
    pub end_time: jiff_sqlx::Timestamp,
    pub location: String,
    pub cover_file_id: Option<Uuid>,
    pub status: String,
    pub published_at: Option<jiff_sqlx::Timestamp>,
    pub scheduled_at: Option<jiff_sqlx::Timestamp>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

pub(super) fn parse_content_status(raw: &str) -> Result<ContentStatus, AppError> {
    match raw {
        "DRAFT" => Ok(ContentStatus::Draft),
        "SCHEDULED" => Ok(ContentStatus::Scheduled),
        "PUBLISHED" => Ok(ContentStatus::Published),
        "ARCHIVED" => Ok(ContentStatus::Archived),
        other => Err(AppError::internal(format!(
            "Status agenda tidak dikenal: {other}"
        ))),
    }
}

impl AgendaDbRow {
    pub(super) fn into_record(self) -> Result<AgendaRecord, AppError> {
        Ok(AgendaRecord {
            id: self.id,
            title: self.title,
            slug: self.slug,
            description: self.description,
            start_time: self.start_time.to_jiff(),
            end_time: self.end_time.to_jiff(),
            location: self.location,
            cover_file_id: self.cover_file_id,
            status: parse_content_status(&self.status)?,
            published_at: self.published_at.map(jiff_sqlx::Timestamp::to_jiff),
            scheduled_at: self.scheduled_at.map(jiff_sqlx::Timestamp::to_jiff),
            author_id: self.author_id,
            version: self.version,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
        })
    }
}

pub(super) fn map_records(rows: Vec<AgendaDbRow>) -> Result<Vec<AgendaRecord>, AppError> {
    rows.into_iter().map(AgendaDbRow::into_record).collect()
}

pub(super) fn map_slug_conflict(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db) = err
        && db.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_SLUG", "Slug agenda sudah digunakan");
    }
    AppError::from(err)
}
