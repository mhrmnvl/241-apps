use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{
    MediaLibraryItemDto, MediaUsageDto, SyncMediaUsageCommand, build_file_usage_references,
    collect_explicit_usages, merge_unique_usages,
};
use super::repo::{commands, queries, usages};
use crate::shared::error::FileUsageReference;
use crate::shared::visibility::{PUBLIC_MEDIA_PATH, extract_editorial_file_ids, extract_media_ids};
use crate::state::PortalState;

pub(crate) async fn list_portal_media(
    state: &PortalState,
) -> Result<Vec<MediaLibraryItemDto>, AppError> {
    let rows = queries::list_portal_media_files(&state.pool).await?;
    let now = Timestamp::now();
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let preview_url = state.s3_presign_cfg.presign_file(
            &row.storage_key,
            &row.mime_type,
            &row.original_name,
            now,
        )?;
        items.push(MediaLibraryItemDto {
            id: row.id,
            filename: row.filename,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            created_at: row.created_at,
            preview_url,
            public_url: format!("{PUBLIC_MEDIA_PATH}/{}", row.id),
        });
    }
    Ok(items)
}

pub(crate) async fn get_media_usage(
    pool: &PgPool,
    file_id: Uuid,
    now: Timestamp,
) -> Result<MediaUsageDto, AppError> {
    if !queries::active_file_exists(pool, file_id).await? {
        return Err(AppError::not_found("MEDIA_NOT_FOUND"));
    }
    let used_by = usages::find_usage_owners(pool, file_id, now).await?;
    let is_publicly_reachable = used_by.iter().any(|item| item.is_public);
    Ok(MediaUsageDto {
        file_id,
        is_publicly_reachable,
        used_by,
    })
}

pub(crate) async fn resolve_public_media_url(
    state: &PortalState,
    file_id: Uuid,
    now: Timestamp,
) -> Result<String, AppError> {
    let file = queries::find_public_media_file(&state.pool, file_id, now)
        .await?
        .ok_or_else(|| AppError::not_found("MEDIA_NOT_FOUND"))?;
    state
        .s3_presign_cfg
        .presign_file(&file.storage_key, &file.mime_type, &file.original_name, now)
}

pub async fn find_file_references_tx(
    tx: &mut Transaction<'_, Postgres>,
    file_id: Uuid,
    now: Timestamp,
) -> Result<Vec<FileUsageReference>, AppError> {
    let usages = usages::find_usage_owners(&mut **tx, file_id, now).await?;
    let drafts = usages::find_profile_drafts(&mut **tx).await?;
    let has_profile_draft = drafts
        .iter()
        .any(|draft| extract_editorial_file_ids(draft).contains(&file_id));
    Ok(build_file_usage_references(&usages, has_profile_draft))
}

pub async fn replace_usages_tx(
    tx: &mut Transaction<'_, Postgres>,
    cmd: SyncMediaUsageCommand,
) -> Result<(), AppError> {
    commands::delete_usages_for_owner_tx(tx, cmd.column, cmd.owner_id).await?;
    let raw_body_ids = cmd.body.as_deref().map_or_default(extract_media_ids);
    let active_body_ids = commands::filter_active_file_ids_tx(tx, &raw_body_ids).await?;
    let explicit = collect_explicit_usages(&cmd);
    let merged = merge_unique_usages(explicit, active_body_ids);
    commands::insert_usages_tx(tx, cmd.column, cmd.owner_id, &merged).await
}
