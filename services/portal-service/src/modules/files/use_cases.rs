use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use service_kit::error::AppError;
use service_kit::storage::{delete_or_log, upload_guard::invalid_file_type};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{FileRow, PortalFileResponseDto, is_allowed_image_mime, to_response_dto};
use super::repo::{self, InsertFileParams};
use crate::modules::media;
use crate::shared::upload::{build_storage_key, validate_portal_upload};
use crate::shared::visibility::AppKey;
use crate::state::PortalState;

async fn resolve_category(
    pool: &PgPool,
    category_id: Option<Uuid>,
) -> Result<(Option<Uuid>, Option<String>), AppError> {
    let Some(cid) = category_id else {
        return Ok((None, None));
    };
    match repo::find_category_by_id(pool, cid).await? {
        Some((found_id, name)) => Ok((Some(found_id), Some(name))),
        None => Ok((None, None)),
    }
}

pub async fn upload_portal_file(
    state: &PortalState,
    original_name: &str,
    bytes: Vec<u8>,
    app_key: AppKey,
    category_id: Option<Uuid>,
    uploaded_by_id: Option<Uuid>,
    allow_pdf: bool,
) -> Result<PortalFileResponseDto, AppError> {
    let validated = validate_portal_upload(original_name, bytes, allow_pdf)?;
    let size_bytes = i32::try_from(validated.bytes.len())
        .map_err(|_| AppError::bad_request("INVALID_FILE_SIZE"))?;
    let (resolved_category_id, category_name) = resolve_category(&state.pool, category_id).await?;
    let file_id = Uuid::new_v4();
    let filename = format!("{file_id}.{}", validated.extension);
    let storage_key = build_storage_key(app_key, category_name.as_deref(), &filename);

    state
        .storage
        .put(&storage_key, validated.bytes, validated.mime_type)
        .await?;

    let row = match repo::insert_file(
        &state.pool,
        InsertFileParams {
            id: file_id,
            category_id: resolved_category_id,
            uploaded_by_id,
            filename: &filename,
            original_name: &validated.original_name,
            mime_type: validated.mime_type,
            size_bytes,
            storage_key: &storage_key,
        },
    )
    .await
    {
        Ok(row) => row,
        Err(err) => {
            delete_or_log(state.storage.as_ref(), &storage_key, "unsaved portal file").await;
            return Err(err);
        }
    };

    let url = presign_row(state, &row, Timestamp::now())?;
    Ok(to_response_dto(row, url))
}

fn presign_row(state: &PortalState, row: &FileRow, now: Timestamp) -> Result<String, AppError> {
    state
        .s3_presign_cfg
        .presign_file(&row.storage_key, &row.mime_type, &row.original_name, now)
}

pub(crate) async fn list_files(
    state: &PortalState,
) -> Result<Vec<PortalFileResponseDto>, AppError> {
    let rows = repo::list_active_files(&state.pool).await?;
    let now = Timestamp::now();
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let url = presign_row(state, &row, now)?;
        out.push(to_response_dto(row, url));
    }
    Ok(out)
}

pub(crate) async fn delete_file(state: &PortalState, id: Uuid) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    let file = repo::lock_active_file_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))?;
    let now = Timestamp::now();
    let references = media::find_file_references_tx(&mut tx, id, now).await?;
    if !references.is_empty() {
        return Err(AppError::conflict("FILE_IN_USE").with("references", references));
    }
    if !repo::soft_delete_file_tx(&mut tx, id, now).await? {
        return Err(AppError::not_found("FILE_NOT_FOUND"));
    }
    tx.commit().await?;
    delete_or_log(
        state.storage.as_ref(),
        &file.storage_key,
        "removed portal file",
    )
    .await;
    Ok(())
}

pub async fn find_active_file_by_id(pool: &PgPool, id: Uuid) -> Result<Option<FileRow>, AppError> {
    repo::find_active_file_by_id(pool, id).await
}

fn dedupe_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

async fn assert_active_files_of_type_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
    is_allowed: fn(&str) -> bool,
    allowed: &[&str],
) -> Result<(), AppError> {
    if ids.is_empty() {
        return Ok(());
    }
    let unique = dedupe_uuids(ids);
    let found: HashMap<Uuid, String> = repo::lock_active_file_mimes_tx(tx, &unique)
        .await?
        .into_iter()
        .collect();
    for id in &unique {
        let Some(mime) = found.get(id) else {
            return Err(AppError::bad_request("FILE_NOT_FOUND"));
        };
        if !is_allowed(mime) {
            return Err(invalid_file_type(allowed));
        }
    }
    Ok(())
}

pub async fn assert_active_image_files_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<(), AppError> {
    let allowed = ["JPG", "PNG", "WebP", "GIF"];
    assert_active_files_of_type_tx(tx, ids, is_allowed_image_mime, &allowed).await
}

pub async fn assert_active_pdf_files_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<(), AppError> {
    assert_active_files_of_type_tx(tx, ids, |mime| mime == "application/pdf", &["PDF"]).await
}

pub async fn assert_active_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<(), AppError> {
    if !repo::lock_active_file_share_tx(tx, id).await? {
        return Err(AppError::bad_request("FILE_NOT_FOUND"));
    }
    Ok(())
}

pub async fn assert_active_files_tx(
    tx: &mut Transaction<'_, Postgres>,
    required_ids: &[Uuid],
    extra_lock_ids: &[Uuid],
) -> Result<(), AppError> {
    let combined: Vec<Uuid> = required_ids
        .iter()
        .chain(extra_lock_ids.iter())
        .copied()
        .collect();
    let unique = dedupe_uuids(&combined);
    if unique.is_empty() {
        return Ok(());
    }
    let active: HashSet<Uuid> = repo::lock_active_file_ids_share_tx(tx, &unique)
        .await?
        .into_iter()
        .collect();
    for id in required_ids {
        if !active.contains(id) {
            return Err(AppError::bad_request("FILE_NOT_FOUND"));
        }
    }
    Ok(())
}
