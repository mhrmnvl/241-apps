use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::profiles::domain::ProfileWithAvatarResponseDto;
use crate::modules::profiles::repo::profile_repo;
use crate::shared::s3_presign::presign_get_url;
use crate::state::IdentityState;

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
    profile.avatar_url = presign_get_url(
        &cfg.public_endpoint,
        &cfg.region,
        &cfg.bucket,
        &cfg.access_key_id,
        &cfg.secret_access_key,
        &file.storage_key,
        cfg.expiry_secs,
        Timestamp::now(),
    )
    .ok();
}
