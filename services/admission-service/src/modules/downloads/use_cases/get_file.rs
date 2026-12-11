use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::downloads::domain::DownloadRow;
use crate::modules::downloads::repo;
use crate::state::AdmissionState;

pub(in crate::modules::downloads) async fn execute(
    state: &AdmissionState,
    id: Uuid,
) -> Result<(DownloadRow, StoredObject), AppError> {
    let download = repo::reader::find_by_id(&state.pool, id)
        .await?
        .filter(|row| row.is_active)
        .ok_or_else(|| AppError::not_found("Berkas tidak ditemukan"))?;
    let object = state.storage.get(&download.file_key).await?;
    Ok((download, object))
}
