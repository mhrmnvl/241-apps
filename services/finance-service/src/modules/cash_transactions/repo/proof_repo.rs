use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_by_id;
use crate::modules::cash_transactions::domain::CashTransactionRecord;
use crate::shared::proof_store::{
    NewProofFile, delete_unreferenced_proof_tx, insert_proof_file_tx,
};

pub(in crate::modules::cash_transactions) struct AttachProofResult {
    pub transaction: CashTransactionRecord,
    pub replaced_storage_key: Option<String>,
}

pub(in crate::modules::cash_transactions) async fn attach_proof_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    transaction_id: Uuid,
    proof: NewProofFile,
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

    insert_proof_file_tx(tx, &proof).await?;

    sqlx::query(
        "UPDATE cash_transactions SET proof_file_id = $2, updated_at = NOW() WHERE id = $1",
    )
    .bind(transaction_id)
    .bind(proof.id)
    .execute(&mut **tx)
    .await?;

    let replaced_storage_key = if let Some((prev_id, prev_key)) = previous {
        delete_unreferenced_proof_tx(tx, prev_id, prev_key).await?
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
