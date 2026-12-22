use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::profiles::domain::ProfileWithAvatarResponseDto;
use crate::modules::profiles::repo::profile_repo;
use crate::state::IdentityState;
use platform_core::storage::{S3StorageConfig, presign_get};
use std::time::Duration;

pub async fn execute(
    state: &IdentityState,
    user_id: Uuid,
) -> Result<ProfileWithAvatarResponseDto, AppError> {
    let mut profile = profile_repo::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Profil akun tidak ditemukan"))?;
    attach_avatar_url(state, &mut profile);
    Ok(profile)
}

pub fn attach_avatar_url(state: &IdentityState, profile: &mut ProfileWithAvatarResponseDto) {
    let (Some(file), Some(cfg)) = (&profile.avatar_file, &state.s3_presign) else {
        profile.avatar_url = None;
        return;
    };
    let storage = S3StorageConfig {
        endpoint: cfg.public_endpoint.clone(),
        region: cfg.region.clone(),
        bucket: cfg.bucket.clone(),
        access_key_id: cfg.access_key_id.clone(),
        secret_access_key: cfg.secret_access_key.clone(),
    };
    let expires = Duration::from_secs(cfg.expiry_secs);
    profile.avatar_url = presign_get(&storage, &file.storage_key, expires, Timestamp::now()).ok();
}
