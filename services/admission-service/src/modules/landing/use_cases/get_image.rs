use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::landing::domain::LandingImageRow;
use crate::modules::landing::repo;
use crate::state::AdmissionState;

pub(in crate::modules::landing) async fn execute(
    state: &AdmissionState,
    id: Uuid,
) -> Result<(LandingImageRow, StoredObject), AppError> {
    let image = repo::images::find_image(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Gambar tidak ditemukan"))?;
    let object = state.storage.get(&image.file_key).await?;
    Ok((image, object))
}
