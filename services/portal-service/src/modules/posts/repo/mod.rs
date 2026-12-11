pub(crate) mod commands;
pub(crate) mod discovery_queries;
pub(crate) mod lifecycle_commands;
pub(crate) mod public_queries;
pub(crate) mod queries;
pub(crate) mod slugs;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::PostRecord;
use crate::modules::taxonomy::PostCategoryRefDto;
use crate::shared::visibility::{ContentStatus, PostType};

pub(super) const SELECT_POST_JOIN_CATEGORY: &str = "SELECT
   p.id,
   p.type AS post_type,
   p.title,
   p.slug,
   p.summary,
   p.body,
   p.cover_file_id,
   p.cover_alt_text,
   p.category_id,
   c.name AS category_name,
   c.slug AS category_slug,
   p.status,
   p.published_at,
   p.scheduled_at,
   p.expires_at,
   p.attachment_file_id,
   p.pinned_at,
   p.meta_title,
   p.meta_description,
   p.author_id,
   p.version,
   p.created_at,
   p.updated_at,
   p.deleted_at
 FROM portal_posts p
 LEFT JOIN portal_post_categories c
   ON c.id = p.category_id
  AND c.deleted_at IS NULL ";

pub(super) const VISIBLE_WHERE: &str = "p.deleted_at IS NULL
  AND p.status IN ('SCHEDULED', 'PUBLISHED')
  AND p.published_at IS NOT NULL
  AND p.published_at <= $1";

#[derive(FromRow)]
pub(super) struct PostDbRow {
    id: Uuid,
    post_type: String,
    title: String,
    slug: String,
    summary: String,
    body: String,
    cover_file_id: Option<Uuid>,
    cover_alt_text: Option<String>,
    category_id: Option<Uuid>,
    category_name: Option<String>,
    category_slug: Option<String>,
    status: String,
    published_at: Option<jiff_sqlx::Timestamp>,
    scheduled_at: Option<jiff_sqlx::Timestamp>,
    expires_at: Option<jiff_sqlx::Timestamp>,
    attachment_file_id: Option<Uuid>,
    pinned_at: Option<jiff_sqlx::Timestamp>,
    meta_title: Option<String>,
    meta_description: Option<String>,
    author_id: Uuid,
    version: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    deleted_at: Option<jiff_sqlx::Timestamp>,
}

pub(super) fn parse_post_type(raw: &str) -> Result<PostType, AppError> {
    match raw {
        "BERITA" => Ok(PostType::Berita),
        "ARTIKEL" => Ok(PostType::Artikel),
        "PENGUMUMAN" => Ok(PostType::Pengumuman),
        other => Err(AppError::internal(format!(
            "Tipe konten tidak dikenal: {other}"
        ))),
    }
}

pub(super) fn parse_content_status(raw: &str) -> Result<ContentStatus, AppError> {
    match raw {
        "DRAFT" => Ok(ContentStatus::Draft),
        "SCHEDULED" => Ok(ContentStatus::Scheduled),
        "PUBLISHED" => Ok(ContentStatus::Published),
        "ARCHIVED" => Ok(ContentStatus::Archived),
        other => Err(AppError::internal(format!(
            "Status konten tidak dikenal: {other}"
        ))),
    }
}

impl PostDbRow {
    pub(super) fn into_record(self) -> Result<PostRecord, AppError> {
        let category = match (self.category_id, self.category_name, self.category_slug) {
            (Some(id), Some(name), Some(slug)) => Some(PostCategoryRefDto { id, name, slug }),
            _ => None,
        };
        Ok(PostRecord {
            id: self.id,
            post_type: parse_post_type(&self.post_type)?,
            title: self.title,
            slug: self.slug,
            summary: self.summary,
            body: self.body,
            cover_file_id: self.cover_file_id,
            cover_alt_text: self.cover_alt_text,
            category_id: self.category_id,
            category,
            status: parse_content_status(&self.status)?,
            published_at: self.published_at.map(jiff_sqlx::Timestamp::to_jiff),
            scheduled_at: self.scheduled_at.map(jiff_sqlx::Timestamp::to_jiff),
            expires_at: self.expires_at.map(jiff_sqlx::Timestamp::to_jiff),
            attachment_file_id: self.attachment_file_id,
            pinned_at: self.pinned_at.map(jiff_sqlx::Timestamp::to_jiff),
            meta_title: self.meta_title,
            meta_description: self.meta_description,
            author_id: self.author_id,
            version: self.version,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            deleted_at: self.deleted_at.map(jiff_sqlx::Timestamp::to_jiff),
        })
    }
}

pub(super) fn map_post_records(rows: Vec<PostDbRow>) -> Result<Vec<PostRecord>, AppError> {
    rows.into_iter().map(PostDbRow::into_record).collect()
}

pub(super) fn map_slug_conflict(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db) = err
        && db.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_SLUG", "Slug konten sudah digunakan");
    }
    AppError::from(err)
}
