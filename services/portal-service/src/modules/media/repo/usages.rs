use jiff::Timestamp;
use serde_json::Value;
use service_kit::error::AppError;
use sqlx::{Executor, FromRow, Postgres};
use uuid::Uuid;

use super::super::domain::{MediaUsageOwnerDto, MediaUsageOwnerType, parse_usage_kind};

#[derive(FromRow)]
struct UsageDbRow {
    kind: String,
    post_id: Option<Uuid>,
    agenda_id: Option<Uuid>,
    album_id: Option<Uuid>,
    page_id: Option<Uuid>,
    profile_id: Option<Uuid>,
    work_id: Option<Uuid>,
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
    if let Some(id) = row.work_id {
        return Ok((MediaUsageOwnerType::Work, id));
    }
    Err(AppError::internal("media usage row has no owner"))
}

fn to_owner(row: &UsageDbRow) -> Result<MediaUsageOwnerDto, AppError> {
    let (owner_type, owner_id) = resolve_owner_ref(row)?;
    Ok(MediaUsageOwnerDto {
        kind: parse_usage_kind(&row.kind)?,
        owner_type,
        owner_id,
        title: row.owner_title.clone(),
        is_public: row.is_public,
    })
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
           NULL::uuid AS work_id,
           COALESCE(
             p.title,
             ag.title,
             al.title,
             pg.title,
             ''
           ) AS owner_title,
           (
             COALESCE(p.id IS NOT NULL AND p.deleted_at IS NULL AND p.status IN ('SCHEDULED', 'PUBLISHED') AND p.published_at IS NOT NULL AND p.published_at <= $2, FALSE)
             OR COALESCE(ag.id IS NOT NULL AND ag.deleted_at IS NULL AND ag.status IN ('SCHEDULED', 'PUBLISHED') AND ag.published_at IS NOT NULL AND ag.published_at <= $2, FALSE)
             OR COALESCE(al.id IS NOT NULL AND al.deleted_at IS NULL AND al.status IN ('SCHEDULED', 'PUBLISHED') AND al.published_at IS NOT NULL AND al.published_at <= $2, FALSE)
             OR COALESCE(pg.id IS NOT NULL AND pg.deleted_at IS NULL AND pg.status IN ('SCHEDULED', 'PUBLISHED') AND pg.published_at IS NOT NULL AND pg.published_at <= $2, FALSE)
             OR COALESCE(sp.id IS NOT NULL AND sp.published IS NOT NULL, FALSE)
           ) AS is_public,
           mu.created_at,
           mu.id
         FROM portal_media_usages mu
         LEFT JOIN portal_posts p ON p.id = mu.post_id
         LEFT JOIN portal_agenda_entries ag ON ag.id = mu.agenda_id
         LEFT JOIN portal_gallery_albums al ON al.id = mu.album_id
         LEFT JOIN portal_pages pg ON pg.id = mu.page_id
         LEFT JOIN portal_school_profiles sp ON sp.id = mu.profile_id
         WHERE mu.file_id = $1
         UNION ALL
         SELECT
           'COVER', NULL, NULL, NULL, NULL, NULL, w.id, w.title,
           COALESCE(w.deleted_at IS NULL AND w.status IN ('SCHEDULED', 'PUBLISHED') AND w.published_at <= $2, FALSE),
           w.created_at,
           w.id
         FROM portal_works w
         WHERE w.image_file_id = $1
         ORDER BY created_at ASC, id ASC",
    )
    .bind(file_id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_all(executor)
    .await?;

    rows.iter().map(to_owner).collect()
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
