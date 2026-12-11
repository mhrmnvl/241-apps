pub(crate) mod navigation;
pub(crate) mod pages;
pub(crate) mod public_pages;
pub(crate) mod slugs;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::PageRecord;
use crate::shared::visibility::ContentStatus;

pub(super) const SELECT_PAGE_COLUMNS: &str = "
   p.id,
   p.title,
   p.slug,
   p.body,
   p.meta_title,
   p.meta_description,
   p.status,
   p.published_at,
   p.author_id,
   p.version,
   p.created_at,
   p.updated_at ";

pub(super) const VISIBLE_WHERE: &str = "p.deleted_at IS NULL
  AND p.status IN ('SCHEDULED', 'PUBLISHED')
  AND p.published_at IS NOT NULL
  AND p.published_at <= $1";

#[derive(FromRow)]
pub(super) struct PageDbRow {
    id: Uuid,
    title: String,
    slug: String,
    body: String,
    meta_title: Option<String>,
    meta_description: Option<String>,
    status: String,
    published_at: Option<jiff_sqlx::Timestamp>,
    author_id: Uuid,
    version: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

fn parse_content_status(raw: &str) -> Result<ContentStatus, AppError> {
    match raw {
        "DRAFT" => Ok(ContentStatus::Draft),
        "SCHEDULED" => Ok(ContentStatus::Scheduled),
        "PUBLISHED" => Ok(ContentStatus::Published),
        "ARCHIVED" => Ok(ContentStatus::Archived),
        other => Err(AppError::internal(format!(
            "Status halaman tidak dikenal: {other}"
        ))),
    }
}

impl PageDbRow {
    pub(super) fn into_record(self) -> Result<PageRecord, AppError> {
        Ok(PageRecord {
            id: self.id,
            title: self.title,
            slug: self.slug,
            body: self.body,
            meta_title: self.meta_title,
            meta_description: self.meta_description,
            status: parse_content_status(&self.status)?,
            published_at: self.published_at.map(jiff_sqlx::Timestamp::to_jiff),
            author_id: self.author_id,
            version: self.version,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
        })
    }
}

pub(super) fn map_page_records(rows: Vec<PageDbRow>) -> Result<Vec<PageRecord>, AppError> {
    rows.into_iter().map(PageDbRow::into_record).collect()
}

pub(super) fn map_slug_conflict(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db) = err
        && db.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_SLUG", "Slug halaman sudah digunakan");
    }
    AppError::from(err)
}
