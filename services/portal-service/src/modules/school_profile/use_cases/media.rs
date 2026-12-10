use axum::response::Response;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::repo;
use crate::modules::files::{self, PortalFileResponseDto};
use crate::shared::upload::inline_image_response;
use crate::shared::visibility::{AppKey, extract_editorial_file_ids};
use crate::state::PortalState;

pub(crate) async fn upload_profile_image(
    state: &PortalState,
    actor_id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<PortalFileResponseDto, AppError> {
    files::upload_portal_file(
        state,
        file_name,
        bytes,
        AppKey::Portal,
        None,
        Some(actor_id),
        false,
    )
    .await
}

pub(crate) async fn stream_profile_media(
    state: &PortalState,
    file_id: Uuid,
) -> Result<Response, AppError> {
    let row = repo::find_default_profile(&state.pool)
        .await?
        .ok_or_else(|| AppError::not_found("Media profil tidak ditemukan"))?;
    let in_draft = row
        .draft
        .as_ref()
        .is_some_and(|val| extract_editorial_file_ids(val).contains(&file_id));
    let in_published = row
        .published
        .as_ref()
        .is_some_and(|val| extract_editorial_file_ids(val).contains(&file_id));
    if !in_draft && !in_published {
        return Err(AppError::not_found("Media profil tidak ditemukan"));
    }
    let file = files::find_active_file_by_id(&state.pool, file_id)
        .await?
        .ok_or_else(|| AppError::not_found("Media profil tidak ditemukan"))?;
    let stored = state.storage.get(&file.storage_key).await?;
    Ok(inline_image_response(stored.bytes, &file.mime_type))
}
