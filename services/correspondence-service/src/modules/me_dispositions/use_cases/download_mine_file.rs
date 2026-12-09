use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::me_dispositions::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(StoredObject, String), AppError> {
    let assignee_user_id = user.user_uuid()?;
    let disposition = repo::find_mine_by_id(&state.pool, id, assignee_user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Disposisi tidak ditemukan"))?;
    let storage_key = disposition
        .incoming_letter
        .file_storage_key
        .ok_or_else(|| AppError::not_found("File surat masuk belum diunggah"))?;
    let object = state.storage.get(&storage_key).await?;
    let original_name = disposition
        .incoming_letter
        .file_original_name
        .unwrap_or_else(|| "incoming-letter".to_owned());
    Ok((object, original_name))
}
