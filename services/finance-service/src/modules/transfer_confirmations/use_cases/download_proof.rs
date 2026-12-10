use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::transfer_confirmations::domain::TransferConfirmationProofFileRow;
use crate::modules::transfer_confirmations::repo::reader;
use crate::state::FinanceState;

pub(in crate::modules::transfer_confirmations) async fn execute(
    state: &FinanceState,
    id: Uuid,
    owner_user_id: Option<Uuid>,
) -> Result<(TransferConfirmationProofFileRow, StoredObject), AppError> {
    let record = match owner_user_id {
        Some(uid) => reader::find_by_id_for_payer(&state.pool, id, uid).await?,
        None => reader::find_by_id(&state.pool, id).await?,
    }
    .ok_or_else(|| AppError::not_found("Konfirmasi transfer tidak ditemukan"))?;

    let stored = state.storage.get(&record.proof_file.storage_key).await?;
    Ok((record.proof_file, stored))
}
