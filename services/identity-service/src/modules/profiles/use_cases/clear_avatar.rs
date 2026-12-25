use platform_core::error::AppError;
use platform_core::storage::delete_or_log;
use uuid::Uuid;

use crate::modules::profiles::domain::ProfileWithAvatarResponseDto;
use crate::modules::profiles::repo::{avatar_repo, profile_repo};
use crate::state::IdentityState;

use super::get_profile;

pub async fn execute(
    state: &IdentityState,
    user_id: Uuid,
) -> Result<ProfileWithAvatarResponseDto, AppError> {
    let storage = state
        .storage
        .as_ref()
        .ok_or_else(|| AppError::service_unavailable("STORAGE_NOT_CONFIGURED"))?;
    if profile_repo::find_by_user_id(&state.pool, user_id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("PROFILE_NOT_FOUND"));
    }
    let old_key = avatar_repo::clear_avatar_file(&state.pool, user_id).await?;
    if let Some(prev) = old_key {
        delete_or_log(storage.as_ref(), &prev, "cleared avatar").await;
    }
    get_profile::execute(state, user_id).await
}
