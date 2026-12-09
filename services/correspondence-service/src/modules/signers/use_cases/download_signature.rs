use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::signers::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    id: Uuid,
) -> Result<StoredObject, AppError> {
    let signer = repo::find_by_id(&state.pool, id).await?;
    let storage_key = signer
        .as_ref()
        .and_then(|row| row.signature_storage_key.as_deref())
        .ok_or_else(|| AppError::not_found("Gambar tanda tangan tidak ditemukan"))?;
    state.storage.get(storage_key).await
}
