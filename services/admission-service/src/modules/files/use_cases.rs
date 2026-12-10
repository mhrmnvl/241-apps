use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use super::domain::ServableFile;
use super::repo;
use crate::state::AdmissionState;

pub(super) async fn get_admission_file(
    state: &AdmissionState,
    file_id: Uuid,
) -> Result<(ServableFile, StoredObject), AppError> {
    let file = repo::find_servable(&state.pool, file_id)
        .await?
        .ok_or_else(|| AppError::not_found("Berkas tidak ditemukan"))?;
    let object = state.storage.get(&file.storage_key).await?;
    Ok((file, object))
}
