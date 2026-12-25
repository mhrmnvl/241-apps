use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_by_id_on_conn;
use crate::modules::payments::domain::PaymentRow;

pub(in crate::modules::payments) struct NewProofFileParams {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by_id: Uuid,
}

pub(in crate::modules::payments) struct AttachProofResult {
    pub payment: PaymentRow,
    pub replaced_storage_key: Option<String>,
}

pub(in crate::modules::payments) async fn attach_proof_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    payment_id: Uuid,
    proof: NewProofFileParams,
) -> Result<AttachProofResult, AppError> {
    let previous: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT pf.id, pf.storage_key \
         FROM student_payments sp \
         JOIN finance_proof_files pf ON pf.id = sp.proof_file_id \
         WHERE sp.id = $1",
    )
    .bind(payment_id)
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

    sqlx::query("UPDATE student_payments SET proof_file_id = $2, updated_at = NOW() WHERE id = $1")
        .bind(payment_id)
        .bind(proof.id)
        .execute(&mut **tx)
        .await?;

    let replaced_storage_key = if let Some((prev_id, prev_key)) = previous {
        maybe_delete_unreferenced_proof_tx(tx, prev_id, prev_key).await?
    } else {
        None
    };

    let payment = find_by_id_on_conn(&mut *tx, payment_id)
        .await?
        .ok_or_else(|| AppError::internal("Payment could not be loaded after the proof upload"))?;
    Ok(AttachProofResult {
        payment,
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
