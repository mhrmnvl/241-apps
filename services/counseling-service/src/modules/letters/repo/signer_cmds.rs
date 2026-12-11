use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::attachments::lock_active_attachment_in_tx;
use crate::modules::letters::domain::{SignerRoleSlot, UpdateSignerInput};
use crate::modules::letters::repo::LetterSignerRecord;
use crate::modules::letters::repo::signers::{SIGNER_COLS, clear_default_for_slot};

#[derive(FromRow)]
struct CurrentSignerState {
    role_slot: SignerRoleSlot,
    is_default: bool,
}

pub(in crate::modules::letters) async fn update_signer(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateSignerInput,
) -> Result<LetterSignerRecord, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<CurrentSignerState> = sqlx::query_as(
        "SELECT role_slot::text AS role_slot, is_default
         FROM counseling_signers
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let current =
        current.ok_or_else(|| AppError::not_found("Penandatangan surat tidak ditemukan"))?;
    let target_slot = input.role_slot.unwrap_or(current.role_slot);
    let target_default = input.is_default.unwrap_or(current.is_default);
    if target_default {
        clear_default_for_slot(&mut tx, target_slot, Some(id)).await?;
    }
    let sql = format!(
        "UPDATE counseling_signers
         SET employee_id = CASE WHEN $2 THEN $3 ELSE employee_id END,
             user_id = CASE WHEN $4 THEN $5 ELSE user_id END,
             name = COALESCE($6, name),
             title = COALESCE($7, title),
             nip = CASE WHEN $8 THEN $9 ELSE nip END,
             role_slot = $10::text,
             is_default = $11,
             is_active = COALESCE($12, is_active),
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {SIGNER_COLS}"
    );
    let updated: LetterSignerRecord = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(input.employee_id.is_changed())
        .bind(input.employee_id.value().copied())
        .bind(input.user_id.is_changed())
        .bind(input.user_id.value().copied())
        .bind(&input.name)
        .bind(&input.title)
        .bind(input.nip.is_changed())
        .bind(input.nip.value())
        .bind(target_slot)
        .bind(target_default)
        .bind(input.is_active)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(updated)
}

pub(in crate::modules::letters) async fn soft_delete_signer(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let row: Option<(Option<Uuid>,)> = sqlx::query_as(
        "UPDATE counseling_signers
         SET deleted_at = now(), is_default = FALSE, is_active = FALSE, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING signature_attachment_id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(|(att,)| att)
        .ok_or_else(|| AppError::not_found("Penandatangan surat tidak ditemukan"))
}

pub(in crate::modules::letters) async fn update_signer_signature(
    pool: &PgPool,
    id: Uuid,
    attachment_id: Uuid,
) -> Result<(LetterSignerRecord, Option<Uuid>), AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<(Option<Uuid>,)> = sqlx::query_as(
        "SELECT signature_attachment_id
         FROM counseling_signers
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (old_sig,) =
        current.ok_or_else(|| AppError::not_found("Penandatangan surat tidak ditemukan"))?;
    lock_active_attachment_in_tx(&mut tx, attachment_id).await?;
    let sql = format!(
        "UPDATE counseling_signers
         SET signature_attachment_id = $2, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {SIGNER_COLS}"
    );
    let updated: LetterSignerRecord = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(attachment_id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((updated, old_sig))
}
