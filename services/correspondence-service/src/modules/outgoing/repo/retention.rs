use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::outgoing::domain::{ArchiveFileMeta, OutgoingLetter, OutgoingLetterStatus};
use crate::modules::outgoing::repo::{OUTGOING_COLS, lock_by_id_for_update, map_outgoing_letter};

pub(in crate::modules::outgoing) async fn set_archive_file(
    pool: &PgPool,
    id: Uuid,
    actor_id: Uuid,
    meta: &ArchiveFileMeta,
) -> Result<(OutgoingLetter, Option<String>), AppError> {
    let mut tx = pool.begin().await?;
    let existing = lock_by_id_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    if existing.status == OutgoingLetterStatus::Void {
        return Err(AppError::conflict(
            "LETTER_STATUS_INVALID",
            "File arsip tidak dapat diunggah untuk surat yang sudah dibatalkan",
        ));
    }
    let previous_key = existing.archive_file_storage_key;
    let sql = format!(
        "UPDATE outgoing_letters
         SET archive_file_storage_key = $3,
             archive_file_original_name = $4,
             archive_file_mime_type = $5,
             archive_file_size_bytes = $6,
             updated_by_id = $2,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {OUTGOING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor_id)
        .bind(&meta.storage_key)
        .bind(&meta.original_name)
        .bind(&meta.mime_type)
        .bind(meta.size_bytes)
        .fetch_one(&mut *tx)
        .await?;
    let updated = map_outgoing_letter(&row)?;
    tx.commit().await?;
    Ok((updated, previous_key))
}

pub(in crate::modules::outgoing) async fn is_archive_key_referenced(
    pool: &PgPool,
    storage_key: &str,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM outgoing_letters
            WHERE deleted_at IS NULL AND archive_file_storage_key = $1
         )",
    )
    .bind(storage_key)
    .fetch_one(pool)
    .await?)
}
