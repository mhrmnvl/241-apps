use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{FileRow, PortalFileResponseDto, is_allowed_image_mime, to_response_dto};
use super::repo::{self, InsertFileParams};
use crate::modules::media;
use crate::shared::error::PortalHttpError;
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
    uploaded_by: Option<Uuid>,
    allow_pdf: bool,
) -> Result<PortalFileResponseDto, AppError> {
    let validated = validate_portal_upload(original_name, bytes, allow_pdf)?;
    let size_bytes = i32::try_from(validated.bytes.len())
        .map_err(|_| AppError::bad_request("Ukuran file tidak valid"))?;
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
            uploaded_by,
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
            if let Err(cleanup_err) = state.storage.delete(&storage_key).await {
                tracing::warn!(
                    storage_key = %storage_key,
                    error = %cleanup_err,
                    "failed to delete S3 object after DB insert error"
                );
            }
            return Err(err);
        }
    };

    let url = state
        .s3_presign_cfg
        .presign_get(&row.storage_key, Timestamp::now())?;
    Ok(to_response_dto(row, url))
}

pub(crate) async fn list_files(
    state: &PortalState,
) -> Result<Vec<PortalFileResponseDto>, AppError> {
    let rows = repo::list_active_files(&state.pool).await?;
    let now = Timestamp::now();
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let url = state.s3_presign_cfg.presign_get(&row.storage_key, now)?;
        out.push(to_response_dto(row, url));
    }
    Ok(out)
}

pub(crate) async fn delete_file(state: &PortalState, id: Uuid) -> Result<(), PortalHttpError> {
    let mut tx = state.pool.begin().await?;
    let file = repo::lock_active_file_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("File tidak ditemukan"))?;
    let now = Timestamp::now();
    let references = media::find_file_references_tx(&mut tx, id, now).await?;
    if !references.is_empty() {
        return Err(PortalHttpError::file_in_use(
            "File masih digunakan dan tidak dapat dihapus",
            references,
        ));
    }
    if !repo::soft_delete_file_tx(&mut tx, id, now).await? {
        return Err(AppError::not_found("File tidak ditemukan").into());
    }
    tx.commit().await?;
    if let Err(err) = state.storage.delete(&file.storage_key).await {
        tracing::warn!(
            file_id = %id,
            storage_key = %file.storage_key,
            error = %err,
            "failed to delete S3 object after file soft-delete"
        );
    }
    Ok(())
}

pub async fn find_active_file_by_id(pool: &PgPool, id: Uuid) -> Result<Option<FileRow>, AppError> {
    repo::find_active_file_by_id(pool, id).await
}

fn dedupe_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

fn validate_image_mimes(unique: &[Uuid], found_rows: Vec<(Uuid, String)>) -> Result<(), AppError> {
    let found: HashMap<Uuid, String> = found_rows.into_iter().collect();
    for id in unique {
        let Some(mime) = found.get(id) else {
            return Err(AppError::bad_request_code(
                "INVALID_FILE",
                "File tidak ditemukan atau sudah dihapus",
            ));
        };
        if !is_allowed_image_mime(mime) {
            return Err(AppError::bad_request_code(
                "INVALID_FILE_TYPE",
                "File harus berupa gambar (JPG, PNG, WebP, atau GIF)",
            ));
        }
    }
    Ok(())
}

pub async fn assert_active_image_files_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<(), AppError> {
    if ids.is_empty() {
        return Ok(());
    }
    let unique = dedupe_uuids(ids);
    let rows = repo::lock_active_file_mimes_tx(tx, &unique).await?;
    validate_image_mimes(&unique, rows)
}

pub async fn assert_active_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<(), AppError> {
    if !repo::lock_active_file_share_tx(tx, id).await? {
        return Err(AppError::bad_request_code(
            "INVALID_FILE",
            "File tidak ditemukan atau sudah dihapus",
        ));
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
            return Err(AppError::bad_request_code(
                "INVALID_FILE",
                "File tidak ditemukan atau sudah dihapus",
            ));
        }
    }
    Ok(())
}
