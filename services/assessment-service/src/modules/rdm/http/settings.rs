use axum::Json;
use axum::extract::State;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;

use super::super::dto::{RdmSettingDto, ReplaceRdmSettingRequest};
use super::super::use_cases::settings;
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/assessment-settings/rdm",
    tag = "RDM Settings",
    responses(
        (status = 200, body = ApiResponse<RdmSettingDto>),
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
