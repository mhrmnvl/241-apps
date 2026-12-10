use axum::Json;
use axum::extract::State;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::super::dtos::{RdmSettingDto, ReplaceRdmSettingRequest};
use super::super::use_cases::settings;
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/assessment-settings/rdm",
    tag = "RDM Settings",
    responses(
        (status = 200, body = ApiResponse<RdmSettingDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_get_setting(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<RdmSettingDto>, AppError> {
    assert_permissions(&user, &["assessment-settings.read"])?;
    Ok(ApiResponse::ok(settings::get_setting(&state).await?))
}

#[utoipa::path(
    put,
    path = "/assessment-settings/rdm",
    tag = "RDM Settings",
    request_body = ReplaceRdmSettingRequest,
    responses(
        (status = 200, body = ApiResponse<RdmSettingDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_replace_setting(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<ReplaceRdmSettingRequest>,
) -> Result<ApiResponse<RdmSettingDto>, AppError> {
    assert_permissions(&user, &["assessment-settings.update"])?;
    Ok(ApiResponse::ok(
        settings::replace_setting(&state, body).await?,
    ))
}
