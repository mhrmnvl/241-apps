use platform_core::error::AppError;
use platform_core::storage::ObjectStoragePort;
use uuid::Uuid;

use crate::modules::cash_transactions::domain::assert_proof_attachable_status;
use crate::modules::cash_transactions::dto::CashTransactionDto;
use crate::modules::cash_transactions::repo::proof_repo::{
    AttachProofResult, NewProofFileParams, attach_proof_file_tx,
};
use crate::modules::cash_transactions::repo::reader::{find_by_id, find_by_id_for_update_tx};
use crate::shared::proof_upload::{
    ProofUploadError, build_proof_storage_key, validate_proof_upload,
};
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
    actor_id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<CashTransactionDto, ProofUploadError> {
    let validated = validate_proof_upload(file_name, bytes)?;
    let size_bytes = i32::try_from(validated.size_bytes)
        .map_err(|_| AppError::bad_request("Ukuran berkas bukti tidak valid"))?;

    let existing = find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Transaksi kas tidak ditemukan"))?;
    assert_proof_attachable_status(existing.status)?;

    let proof_id = Uuid::new_v4();
    let storage_key = build_proof_storage_key(proof_id);
    state
        .storage
        .put(&storage_key, validated.bytes, validated.mime_type)
        .await?;

    let params = NewProofFileParams {
        id: proof_id,
        original_name: validated.original_name,
        mime_type: validated.mime_type.to_owned(),
        size_bytes,
        storage_key: storage_key.clone(),
        uploaded_by: actor_id,
    };

    match commit_proof_attachment(state, id, params).await {
        Ok(result) => {
            if let Some(old_key) = result.replaced_storage_key {
                delete_object_safely(state.storage.as_ref(), &old_key).await;
            }
            Ok(CashTransactionDto::from(result.transaction))
        }
        Err(err) => {
            delete_object_safely(state.storage.as_ref(), &storage_key).await;
            Err(err.into())
        }
    }
}

async fn commit_proof_attachment(
    state: &FinanceState,
    id: Uuid,
    params: NewProofFileParams,
) -> Result<AttachProofResult, AppError> {
    let mut tx = state.pool.begin().await?;
    let locked = find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Transaksi kas tidak ditemukan"))?;
    assert_proof_attachable_status(locked.status)?;
    let result = attach_proof_file_tx(&mut tx, locked.id, params).await?;
    tx.commit().await?;
    Ok(result)
}

async fn delete_object_safely(storage: &dyn ObjectStoragePort, key: &str) {
    if let Err(err) = storage.delete(key).await {
        tracing::error!(storage_key = %key, error = %err, "failed to delete proof object");
    }
}
