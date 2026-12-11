use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use super::super::domain::{
    MediaUsageOwnerDto, MediaUsageOwnerType, PortalMediaFileRecord, parse_usage_kind,
};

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

#[derive(FromRow)]
struct UsageDbRow {
    kind: String,
    post_id: Option<Uuid>,
    agenda_id: Option<Uuid>,
    album_id: Option<Uuid>,
    page_id: Option<Uuid>,
    profile_id: Option<Uuid>,
    owner_title: String,
    is_public: bool,
}

fn resolve_owner_ref(row: &UsageDbRow) -> Result<(MediaUsageOwnerType, Uuid), AppError> {
    if let Some(id) = row.post_id {
        return Ok((MediaUsageOwnerType::Post, id));
    }
    if let Some(id) = row.agenda_id {
        return Ok((MediaUsageOwnerType::Agenda, id));
    }
    if let Some(id) = row.album_id {
        return Ok((MediaUsageOwnerType::Album, id));
    }
    if let Some(id) = row.page_id {
        return Ok((MediaUsageOwnerType::Page, id));
    }
    if let Some(id) = row.profile_id {
        return Ok((MediaUsageOwnerType::Profile, id));
    }
    Err(AppError::internal(
        "Baris penggunaan media tidak memiliki pemilik",
    ))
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

pub(crate) async fn find_public_media_storage_key(
    pool: &PgPool,
    file_id: Uuid,
    now: Timestamp,
) -> Result<Option<String>, AppError> {
    let key: Option<String> = sqlx::query_scalar(
        "SELECT f.storage_key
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
           )",
    )
    .bind(file_id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(pool)
    .await?;
    Ok(key)
}

pub(crate) async fn find_usage_owners<'e, E>(
    executor: E,
    file_id: Uuid,
    now: Timestamp,
) -> Result<Vec<MediaUsageOwnerDto>, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<UsageDbRow> = sqlx::query_as(
        "SELECT
           mu.kind,
           mu.post_id,
           mu.agenda_id,
           mu.album_id,
           mu.page_id,
           mu.profile_id,
           COALESCE(
             p.title,
             ag.title,
             al.title,
             pg.title,
             CASE WHEN sp.id IS NOT NULL THEN 'Profil Madrasah' ELSE '' END
           ) AS owner_title,
           (
             COALESCE(p.id IS NOT NULL AND p.deleted_at IS NULL AND p.status IN ('SCHEDULED', 'PUBLISHED') AND p.published_at IS NOT NULL AND p.published_at <= $2, FALSE)
             OR COALESCE(ag.id IS NOT NULL AND ag.deleted_at IS NULL AND ag.status IN ('SCHEDULED', 'PUBLISHED') AND ag.published_at IS NOT NULL AND ag.published_at <= $2, FALSE)
             OR COALESCE(al.id IS NOT NULL AND al.deleted_at IS NULL AND al.status IN ('SCHEDULED', 'PUBLISHED') AND al.published_at IS NOT NULL AND al.published_at <= $2, FALSE)
             OR COALESCE(pg.id IS NOT NULL AND pg.deleted_at IS NULL AND pg.status IN ('SCHEDULED', 'PUBLISHED') AND pg.published_at IS NOT NULL AND pg.published_at <= $2, FALSE)
             OR COALESCE(sp.id IS NOT NULL AND sp.published IS NOT NULL, FALSE)
           ) AS is_public
         FROM portal_media_usages mu
         LEFT JOIN portal_posts p ON p.id = mu.post_id
         LEFT JOIN portal_agenda_entries ag ON ag.id = mu.agenda_id
         LEFT JOIN portal_gallery_albums al ON al.id = mu.album_id
         LEFT JOIN portal_pages pg ON pg.id = mu.page_id
         LEFT JOIN portal_school_profiles sp ON sp.id = mu.profile_id
         WHERE mu.file_id = $1
         ORDER BY mu.created_at ASC, mu.id ASC",
    )
    .bind(file_id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_all(executor)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let kind = parse_usage_kind(&row.kind)?;
        let (owner_type, owner_id) = resolve_owner_ref(&row)?;
        out.push(MediaUsageOwnerDto {
            kind,
            owner_type,
            owner_id,
            title: row.owner_title,
            is_public: row.is_public,
        });
    }
    Ok(out)
}

pub(crate) async fn find_profile_drafts<'e, E>(executor: E) -> Result<Vec<Value>, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let drafts: Vec<Value> =
        sqlx::query_scalar("SELECT draft FROM portal_school_profiles WHERE draft IS NOT NULL")
            .fetch_all(executor)
            .await?;
    Ok(drafts)
}
