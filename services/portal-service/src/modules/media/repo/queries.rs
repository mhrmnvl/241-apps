use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::PortalMediaFileRecord;

#[derive(FromRow)]
struct MediaFileDbRow {
    id: Uuid,
    filename: String,
    original_name: String,
    mime_type: String,
    size_bytes: i32,
    storage_key: String,
    created_at: jiff_sqlx::Timestamp,
}

pub(crate) async fn list_portal_media_files(
    pool: &PgPool,
) -> Result<Vec<PortalMediaFileRecord>, AppError> {
    let rows: Vec<MediaFileDbRow> = sqlx::query_as(
        "SELECT id, filename, original_name, mime_type, size_bytes, storage_key, created_at
         FROM files
         WHERE deleted_at IS NULL
           AND (storage_key LIKE 'portal/%' OR storage_key LIKE '%/portal/%')
         ORDER BY created_at DESC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| PortalMediaFileRecord {
            id: row.id,
            filename: row.filename,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            storage_key: row.storage_key,
            created_at: row.created_at.to_jiff(),
        })
        .collect())
}

pub(crate) async fn active_file_exists(pool: &PgPool, file_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM files WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(file_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

#[derive(sqlx::FromRow)]
pub(crate) struct PublicMediaFile {
    pub storage_key: String,
    pub mime_type: String,
    pub original_name: String,
}

pub(crate) async fn find_public_media_file(
    pool: &PgPool,
    file_id: Uuid,
    now: Timestamp,
) -> Result<Option<PublicMediaFile>, AppError> {
    let file = sqlx::query_as(
        "SELECT f.storage_key, f.mime_type, f.original_name
         FROM files f
         WHERE f.id = $1
           AND f.deleted_at IS NULL
           AND EXISTS (
             SELECT 1
             FROM portal_media_usages mu
             LEFT JOIN portal_posts p ON p.id = mu.post_id
             LEFT JOIN portal_agenda_entries ag ON ag.id = mu.agenda_id
             LEFT JOIN portal_gallery_albums al ON al.id = mu.album_id
             LEFT JOIN portal_pages pg ON pg.id = mu.page_id
             LEFT JOIN portal_school_profiles sp ON sp.id = mu.profile_id
             WHERE mu.file_id = f.id
               AND (
                 (p.id IS NOT NULL AND p.deleted_at IS NULL AND p.status IN ('SCHEDULED', 'PUBLISHED') AND p.published_at IS NOT NULL AND p.published_at <= $2)
                 OR (ag.id IS NOT NULL AND ag.deleted_at IS NULL AND ag.status IN ('SCHEDULED', 'PUBLISHED') AND ag.published_at IS NOT NULL AND ag.published_at <= $2)
                 OR (al.id IS NOT NULL AND al.deleted_at IS NULL AND al.status IN ('SCHEDULED', 'PUBLISHED') AND al.published_at IS NOT NULL AND al.published_at <= $2)
                 OR (pg.id IS NOT NULL AND pg.deleted_at IS NULL AND pg.status IN ('SCHEDULED', 'PUBLISHED') AND pg.published_at IS NOT NULL AND pg.published_at <= $2)
                 OR (sp.id IS NOT NULL AND sp.published IS NOT NULL)
               )
             UNION ALL
             SELECT 1
             FROM portal_works w
             WHERE w.image_file_id = f.id
               AND w.deleted_at IS NULL AND w.status IN ('SCHEDULED', 'PUBLISHED') AND w.published_at <= $2
           )",
    )
    .bind(file_id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(pool)
    .await?;
    Ok(file)
}
