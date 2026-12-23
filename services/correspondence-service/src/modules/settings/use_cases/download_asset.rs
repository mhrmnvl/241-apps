use platform_core::error::AppError;
use platform_core::storage::StoredObject;

use crate::modules::settings::domain::SettingAssetSlot;
use crate::modules::settings::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    slot: SettingAssetSlot,
) -> Result<StoredObject, AppError> {
    let setting = repo::find_default(&state.pool).await?;
    let storage_key = setting
        .as_ref()
        .and_then(|row| row.storage_key(slot))
        .ok_or_else(|| AppError::not_found("LETTERHEAD_ASSET_NOT_UPLOADED"))?;
    state.storage.get(storage_key).await
}
