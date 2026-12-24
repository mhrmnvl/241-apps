use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_by_id_on_conn;
use crate::modules::payments::domain::PaymentRow;
use crate::shared::proof_store::{
    NewProofFile, delete_unreferenced_proof_tx, insert_proof_file_tx,
};

pub(in crate::modules::payments) struct AttachProofResult {
    pub payment: PaymentRow,
    pub replaced_storage_key: Option<String>,
}

pub(in crate::modules::payments) async fn attach_proof_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    payment_id: Uuid,
    proof: NewProofFile,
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

    insert_proof_file_tx(tx, &proof).await?;

    sqlx::query("UPDATE student_payments SET proof_file_id = $2, updated_at = now() WHERE id = $1")
        .bind(payment_id)
        .bind(proof.id)
        .execute(&mut **tx)
        .await?;

    let replaced_storage_key = if let Some((prev_id, prev_key)) = previous {
        delete_unreferenced_proof_tx(tx, prev_id, prev_key).await?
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
