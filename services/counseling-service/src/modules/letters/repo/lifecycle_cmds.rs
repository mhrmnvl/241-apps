use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::attachments::lock_active_attachment_in_tx;
use crate::modules::letters::domain::LetterStatus;
use crate::modules::letters::repo::LetterRecord;
use crate::modules::letters::repo::commands::lock_letter_for_update;
use crate::modules::letters::repo::queries::find_letter_by_id;

pub(in crate::modules::letters) async fn soft_delete_draft_letter(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_letter_for_update(&mut tx, id).await?;
    if !status.can_edit_draft() {
        return Err(AppError::conflict(
            "LETTER_NOT_DRAFT",
            "Hanya surat berstatus DRAFT yang dapat dihapus",
        ));
    }
    let att_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT attachment_id FROM counseling_letter_attachments WHERE letter_id = $1",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE counseling_letters
         SET deleted_at = now(), updated_by_user_id = $2, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(actor_uuid)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(att_ids)
}

pub(in crate::modules::letters) async fn void_letter(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
    void_reason: &str,
) -> Result<LetterRecord, AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_letter_for_update(&mut tx, id).await?;
    if !status.can_archive_or_void() {
        return Err(AppError::conflict(
            "LETTER_CANNOT_VOID",
            "Hanya surat berstatus ISSUED atau SIGNED_ARCHIVED yang dapat dibatalkan",
        ));
    }
    sqlx::query(
        "UPDATE counseling_letters
         SET status = 'VOID',
             voided_at = now(),
             voided_by_user_id = $2,
             void_reason = $3,
             updated_by_user_id = $2,
             updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(actor_uuid)
    .bind(void_reason)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    find_letter_by_id(pool, id).await
}

pub(in crate::modules::letters) async fn set_signed_archive(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
    attachment_id: Uuid,
) -> Result<(LetterRecord, Option<Uuid>), AppError> {
    let mut tx = pool.begin().await?;
    let row: Option<(String, Option<Uuid>)> = sqlx::query_as(
        "SELECT status, signed_archive_attachment_id
         FROM counseling_letters
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (status_raw, old_archive_id) =
        row.ok_or_else(|| AppError::not_found("Surat tidak ditemukan"))?;
    let status = LetterStatus::from_db(&status_raw)?;
    if !status.can_archive_or_void() {
        return Err(AppError::conflict(
            "LETTER_CANNOT_ARCHIVE",
            "Scan bertanda tangan hanya dapat diunggah untuk surat berstatus ISSUED atau SIGNED_ARCHIVED",
        ));
    }
    lock_active_attachment_in_tx(&mut tx, attachment_id).await?;
    sqlx::query(
        "UPDATE counseling_letters
         SET signed_archive_attachment_id = $2,
             status = 'SIGNED_ARCHIVED',
             updated_by_user_id = $3,
             updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(attachment_id)
    .bind(actor_uuid)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let updated = find_letter_by_id(pool, id).await?;
    Ok((updated, old_archive_id))
}
