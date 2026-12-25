use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::CreateConfirmationRepoInput;
use super::reader::find_by_id_on_conn;
use crate::modules::transfer_confirmations::domain::TransferConfirmationRow;

pub(in crate::modules::transfer_confirmations) async fn create_with_proof_and_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateConfirmationRepoInput,
) -> Result<TransferConfirmationRow, AppError> {
    sqlx::query(
        "INSERT INTO finance_proof_files \
         (id, original_name, mime_type, size_bytes, storage_key, uploaded_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(input.proof_file.id)
    .bind(&input.proof_file.original_name)
    .bind(&input.proof_file.mime_type)
    .bind(input.proof_file.size_bytes)
    .bind(&input.proof_file.storage_key)
    .bind(input.proof_file.uploaded_by_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO transfer_confirmations \
         (id, confirmation_number, payer_user_id, target_cash_account_id, \
          transfer_date, amount, proof_file_id, note, status) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'PENDING')",
    )
    .bind(input.id)
    .bind(&input.confirmation_number)
    .bind(input.payer_user_id)
    .bind(input.target_cash_account_id)
    .bind(jiff_sqlx::Date::from(input.transfer_date))
    .bind(input.amount)
    .bind(input.proof_file.id)
    .bind(input.note.as_deref())
    .execute(&mut **tx)
    .await?;

    insert_items_tx(tx, input.id, &input.items).await?;
    find_by_id_on_conn(&mut *tx, input.id)
        .await?
        .ok_or_else(|| {
            AppError::internal("Transfer confirmation could not be loaded after creation")
        })
}

async fn insert_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    confirmation_id: Uuid,
    items: &[super::NewConfirmationItemRepoInput],
) -> Result<(), AppError> {
    let base_time = Timestamp::now();
    for (idx, item) in items.iter().enumerate() {
        let offset_ms = i64::try_from(idx).unwrap_or(0);
        let created_at = base_time + SignedDuration::from_millis(offset_ms);
        sqlx::query(
            "INSERT INTO transfer_confirmation_items \
             (id, confirmation_id, bill_id, bill_item_id, amount, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(item.id)
        .bind(confirmation_id)
        .bind(item.bill_id)
        .bind(item.bill_item_id)
        .bind(item.amount)
        .bind(jiff_sqlx::Timestamp::from(created_at))
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub(in crate::modules::transfer_confirmations) async fn mark_approved_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    student_payment_id: Uuid,
    reviewed_by_id: Uuid,
    reviewed_at: Timestamp,
) -> Result<TransferConfirmationRow, AppError> {
    sqlx::query(
        "UPDATE transfer_confirmations \
         SET status = 'APPROVED', \
             student_payment_id = $2, \
             reviewed_by_id = $3, \
             reviewed_at = $4, \
             rejection_reason = NULL, \
             updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(student_payment_id)
    .bind(reviewed_by_id)
    .bind(jiff_sqlx::Timestamp::from(reviewed_at))
    .execute(&mut **tx)
    .await?;

    find_by_id_on_conn(&mut *tx, id).await?.ok_or_else(|| {
        AppError::internal("Transfer confirmation could not be loaded after approval")
    })
}

pub(in crate::modules::transfer_confirmations) async fn mark_rejected_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    rejection_reason: &str,
    reviewed_by_id: Uuid,
    reviewed_at: Timestamp,
) -> Result<TransferConfirmationRow, AppError> {
    sqlx::query(
        "UPDATE transfer_confirmations \
         SET status = 'REJECTED', \
             rejection_reason = $2, \
             reviewed_by_id = $3, \
             reviewed_at = $4, \
             updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(rejection_reason)
    .bind(reviewed_by_id)
    .bind(jiff_sqlx::Timestamp::from(reviewed_at))
    .execute(&mut **tx)
    .await?;

    find_by_id_on_conn(&mut *tx, id).await?.ok_or_else(|| {
        AppError::internal("Transfer confirmation could not be loaded after rejection")
    })
}
