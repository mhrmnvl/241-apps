use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_by_id;
use crate::modules::cash_transactions::domain::CashTransactionRecord;

pub(in crate::modules::cash_transactions) struct NewProofFileParams {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by_id: Uuid,
}

pub(in crate::modules::cash_transactions) struct AttachProofResult {
    pub transaction: CashTransactionRecord,
    pub replaced_storage_key: Option<String>,
}

pub(in crate::modules::cash_transactions) async fn attach_proof_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    transaction_id: Uuid,
    proof: NewProofFileParams,
) -> Result<AttachProofResult, AppError> {
    let previous: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT pf.id, pf.storage_key \
         FROM cash_transactions ct \
         JOIN finance_proof_files pf ON pf.id = ct.proof_file_id \
         WHERE ct.id = $1",
    )
    .bind(transaction_id)
    .fetch_optional(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO finance_proof_files \
         (id, original_name, mime_type, size_bytes, storage_key, uploaded_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(proof.id)
    .bind(&proof.original_name)
    .bind(&proof.mime_type)
    .bind(proof.size_bytes)
    .bind(&proof.storage_key)
    .bind(proof.uploaded_by_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "UPDATE cash_transactions SET proof_file_id = $2, updated_at = NOW() WHERE id = $1",
    )
    .bind(transaction_id)
    .bind(proof.id)
    .execute(&mut **tx)
    .await?;

    let replaced_storage_key = if let Some((prev_id, prev_key)) = previous {
        maybe_delete_unreferenced_proof_tx(tx, prev_id, prev_key).await?
    } else {
        None
    };

    let transaction = find_by_id(&mut **tx, transaction_id)
        .await?
        .ok_or_else(|| {
            AppError::internal("Cash transaction could not be loaded after the proof upload")
        })?;
    Ok(AttachProofResult {
        transaction,
        replaced_storage_key,
    })
}

async fn maybe_delete_unreferenced_proof_tx(
    tx: &mut Transaction<'_, Postgres>,
    proof_id: Uuid,
    storage_key: String,
) -> Result<Option<String>, AppError> {
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM finance_proof_files WHERE id = $1 FOR UPDATE")
            .bind(proof_id)
            .fetch_optional(&mut **tx)
            .await?;
    if locked.is_none() {
        return Ok(None);
    }
    let ref_count: i64 = sqlx::query_scalar(
        "SELECT (\
            (SELECT COUNT(*) FROM cash_transactions WHERE proof_file_id = $1) \
            + (SELECT COUNT(*) FROM student_payments WHERE proof_file_id = $1) \
            + (SELECT COUNT(*) FROM transfer_confirmations WHERE proof_file_id = $1)\
         )::BIGINT",
    )
    .bind(proof_id)
    .fetch_one(&mut **tx)
    .await?;
    if ref_count == 0 {
        sqlx::query("DELETE FROM finance_proof_files WHERE id = $1")
            .bind(proof_id)
            .execute(&mut **tx)
            .await?;
        return Ok(Some(storage_key));
    }
    Ok(None)
}
