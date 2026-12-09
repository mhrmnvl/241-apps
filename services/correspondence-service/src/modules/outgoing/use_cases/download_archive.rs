use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::outgoing::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    id: Uuid,
) -> Result<(StoredObject, String), AppError> {
    let letter = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    let storage_key = letter
        .archive_file_storage_key
        .ok_or_else(|| AppError::not_found("File arsip surat keluar belum diunggah"))?;
    let object = state.storage.get(&storage_key).await?;
    let original_name = letter
        .archive_file_original_name
        .unwrap_or_else(|| "archive".to_owned());
    Ok((object, original_name))
}
