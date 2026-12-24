use platform_core::error::AppError;
use platform_core::storage::StoredObject;

use crate::modules::settings;
use crate::modules::settings::domain::SettingAssetSlot;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    slot: SettingAssetSlot,
) -> Result<StoredObject, AppError> {
    let storage_key = settings::find_asset_key(&state.pool, slot)
        .await?
        .ok_or_else(|| AppError::not_found("LETTERHEAD_ASSET_NOT_UPLOADED"))?;
    state.storage.get(&storage_key).await
}
