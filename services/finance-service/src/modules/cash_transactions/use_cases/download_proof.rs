use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::cash_transactions::domain::FinanceProofFileRecord;
use crate::modules::cash_transactions::repo::reader::find_by_id;
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<(FinanceProofFileRecord, StoredObject), AppError> {
    let existing = find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("CASH_TRANSACTION_NOT_FOUND"))?;
    let proof = existing
        .proof_file
        .ok_or_else(|| AppError::not_found("PROOF_NOT_ATTACHED"))?;
    let object = state.storage.get(&proof.storage_key).await?;
    Ok((proof, object))
}
