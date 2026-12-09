use platform_core::error::AppError;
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
        .ok_or_else(|| AppError::service_unavailable("Penyimpanan file belum dikonfigurasi"))?;
    if profile_repo::find_by_user_id(&state.pool, user_id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("Profil akun tidak ditemukan"));
    }
    let old_key = avatar_repo::clear_avatar_file(&state.pool, user_id).await?;
    if let Some(prev) = old_key
        && let Err(err) = storage.delete(&prev).await
    {
        tracing::warn!(key = %prev, error = %err, "failed to delete cleared avatar");
    }
    get_profile::execute(state, user_id).await
}
