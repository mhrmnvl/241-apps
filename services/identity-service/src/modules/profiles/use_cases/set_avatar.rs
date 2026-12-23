use axum::extract::Multipart;
use platform_core::error::AppError;
use platform_core::multipart::read_single_file;
use uuid::Uuid;

use crate::modules::profiles::domain::ProfileWithAvatarResponseDto;
use crate::modules::profiles::repo::{avatar_repo, profile_repo};
use crate::shared::upload::{MAX_AVATAR_BYTES, validate_avatar_upload};
use crate::state::IdentityState;

use super::get_profile;

pub async fn execute(
    state: &IdentityState,
    user_id: Uuid,
    multipart: Multipart,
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

    let file = read_single_file(multipart, "file", "avatar.bin")
        .await
        .map_err(|failure| failure.into_error(MAX_AVATAR_BYTES))?;
    let validated = validate_avatar_upload(&file.name, file.bytes)?;
    let size_bytes = i32::try_from(validated.bytes.len())
        .map_err(|_| AppError::bad_request("INVALID_FILE_SIZE"))?;
    let file_uuid = Uuid::new_v4();
    let filename = format!("{file_uuid}.{}", validated.extension);
    let storage_key = format!("profiles/avatars/{user_id}/{filename}");

    storage
        .put(&storage_key, validated.bytes, validated.mime_type)
        .await?;

    let replaced = avatar_repo::replace_avatar_file(
        &state.pool,
        user_id,
        &filename,
        &validated.original_name,
        validated.mime_type,
        size_bytes,
        &storage_key,
    )
    .await;

    let old_key = match replaced {
        Ok(old_key) => old_key,
        Err(err) => {
            let _ = storage.delete(&storage_key).await;
            return Err(err);
        }
    };
    if let Some(prev) = old_key {
        delete_best_effort(storage.as_ref(), &prev).await;
    }

    get_profile::execute(state, user_id).await
}

async fn delete_best_effort(storage: &dyn platform_core::storage::ObjectStoragePort, key: &str) {
    if let Err(err) = storage.delete(key).await {
        tracing::warn!(key = %key, error = %err, "failed to delete previous avatar");
    }
}
