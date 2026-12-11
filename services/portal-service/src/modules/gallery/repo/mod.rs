pub(crate) mod album_lifecycle;
pub(crate) mod album_slugs;
pub(crate) mod albums;
pub(crate) mod discovery;
pub(crate) mod photos;
pub(crate) mod public;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::{AlbumRecord, GalleryAlbumListItemDto, PhotoRecord};
use crate::shared::visibility::ContentStatus;

pub(super) const SELECT_ALBUM_COLUMNS: &str = "
   a.id,
   a.title,
   a.slug,
   a.description,
   a.event_date,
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
pub(super) struct AlbumDbRow {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: jiff_sqlx::Date,
    pub cover_file_id: Option<Uuid>,
    pub status: String,
    pub published_at: Option<jiff_sqlx::Timestamp>,
    pub scheduled_at: Option<jiff_sqlx::Timestamp>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct AlbumListDbRow {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: jiff_sqlx::Date,
    pub cover_file_id: Option<Uuid>,
    pub status: String,
    pub published_at: Option<jiff_sqlx::Timestamp>,
    pub scheduled_at: Option<jiff_sqlx::Timestamp>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
    pub photo_count: i64,
}

#[derive(FromRow)]
pub(super) struct PhotoDbRow {
    pub id: Uuid,
    pub album_id: Uuid,
    pub file_id: Uuid,
    pub caption: Option<String>,
    pub alt_text: String,
    pub display_order: i32,
    pub created_at: jiff_sqlx::Timestamp,
}

pub(super) fn parse_content_status(raw: &str) -> Result<ContentStatus, AppError> {
    match raw {
        "DRAFT" => Ok(ContentStatus::Draft),
        "SCHEDULED" => Ok(ContentStatus::Scheduled),
        "PUBLISHED" => Ok(ContentStatus::Published),
        "ARCHIVED" => Ok(ContentStatus::Archived),
        other => Err(AppError::internal(format!(
            "Status album tidak dikenal: {other}"
        ))),
    }
}

impl AlbumDbRow {
    pub(super) fn into_record(self) -> Result<AlbumRecord, AppError> {
        Ok(AlbumRecord {
            id: self.id,
            title: self.title,
            slug: self.slug,
            description: self.description,
            event_date: self.event_date.to_jiff(),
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

impl AlbumListDbRow {
    pub(super) fn into_dto(self) -> Result<GalleryAlbumListItemDto, AppError> {
        Ok(GalleryAlbumListItemDto {
            id: self.id,
            title: self.title,
            slug: self.slug,
            description: self.description,
            event_date: self.event_date.to_jiff(),
            cover_file_id: self.cover_file_id,
            status: parse_content_status(&self.status)?,
            published_at: self.published_at.map(jiff_sqlx::Timestamp::to_jiff),
            scheduled_at: self.scheduled_at.map(jiff_sqlx::Timestamp::to_jiff),
            author_id: self.author_id,
            version: self.version,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            photo_count: self.photo_count,
        })
    }
}

impl PhotoDbRow {
    pub(super) fn into_record(self) -> PhotoRecord {
        PhotoRecord {
            id: self.id,
            album_id: self.album_id,
            file_id: self.file_id,
            caption: self.caption,
            alt_text: self.alt_text,
            display_order: self.display_order,
            created_at: self.created_at.to_jiff(),
        }
    }
}

pub(super) fn map_slug_conflict(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db) = err
        && db.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_SLUG", "Slug album sudah digunakan");
    }
    AppError::from(err)
}
