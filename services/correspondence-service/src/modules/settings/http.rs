use axum::extract::{Multipart, Path, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::ToSchema;

use crate::modules::settings::domain::{
    CorrespondenceSetting, SettingAssetSlot, UpdateSettingInput,
};
use crate::modules::settings::use_cases::{
    download_asset, get_setting, update_setting, upload_asset,
};
use crate::shared::upload::{extract_single_file, inline_binary_response};
use crate::state::CorrespondenceState;

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UploadSettingAssetForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/settings",
            get(handle_get_setting).put(handle_update_setting),
        )
        .route(
            "/correspondence/settings/assets/{slot}",
            get(handle_download_setting_asset),
        )
}

pub(crate) fn upload_router() -> Router<CorrespondenceState> {
    Router::new().route(
        "/correspondence/settings/assets/{slot}",
        post(handle_upload_setting_asset),
    )
}

#[utoipa::path(
    get,
    path = "/correspondence/settings",
    tag = "Correspondence Settings",
    responses(
        (status = 200, body = ApiResponse<CorrespondenceSetting>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_setting(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
) -> Result<ApiResponse<CorrespondenceSetting>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-settings.read",
            "correspondence-letters.read",
        ],
    )?;
    Ok(ApiResponse::ok(get_setting::execute(&state).await?))
}

#[utoipa::path(
    put,
    path = "/correspondence/settings",
    tag = "Correspondence Settings",
    request_body = UpdateSettingInput,
    responses(
        (status = 200, body = ApiResponse<CorrespondenceSetting>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_setting(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Json(input): Json<UpdateSettingInput>,
) -> Result<ApiResponse<CorrespondenceSetting>, AppError> {
    assert_permissions(&user, &["correspondence-settings.manage"])?;
    let actor_id = user.user_uuid()?;
    let updated = update_setting::execute(&state, &user.user_id, actor_id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    post,
    path = "/correspondence/settings/assets/{slot}",
    tag = "Correspondence Settings",
    params(("slot" = SettingAssetSlot, Path)),
    request_body(content = UploadSettingAssetForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<CorrespondenceSetting>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_setting_asset(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(raw_slot): Path<String>,
    multipart: Multipart,
) -> Result<ApiResponse<CorrespondenceSetting>, AppError> {
    assert_permissions(&user, &["correspondence-settings.manage"])?;
    let slot = SettingAssetSlot::from_path(&raw_slot)?;
    let actor_id = user.user_uuid()?;
    let (file_name, bytes) = extract_single_file(multipart).await?;
    let updated =
        upload_asset::execute(&state, &user.user_id, actor_id, slot, &file_name, bytes).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    get,
    path = "/correspondence/settings/assets/{slot}",
    tag = "Correspondence Settings",
    params(("slot" = SettingAssetSlot, Path)),
    responses(
        (status = 200, description = "Asset image bytes", content_type = "application/octet-stream"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_setting_asset(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(raw_slot): Path<String>,
) -> Result<Response, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-settings.read",
            "correspondence-letters.read",
        ],
    )?;
    let slot = SettingAssetSlot::from_path(&raw_slot)?;
    let object = download_asset::execute(&state, slot).await?;
    Ok(inline_binary_response(object))
}
