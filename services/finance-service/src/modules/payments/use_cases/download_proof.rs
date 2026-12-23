use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::payments::domain::PaymentProofFileRow;
use crate::modules::payments::repo::reader;
use crate::state::FinanceState;

pub(in crate::modules::payments) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<(PaymentProofFileRow, StoredObject), AppError> {
    let existing = reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("PAYMENT_NOT_FOUND"))?;
    let proof = existing
        .proof_file
        .ok_or_else(|| AppError::not_found("PROOF_NOT_ATTACHED"))?;
    let stored = state.storage.get(&proof.storage_key).await?;
    Ok((proof, stored))
}
