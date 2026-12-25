use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use utoipa::OpenApi;

use super::domain::{AcademicSettingDto, AcademicSettingSummaryDto, UpdateAcademicSettingInput};
use super::use_cases;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_get_settings,
        handle_update_settings,
        handle_get_settings_summary,
    ),
    components(schemas(
        AcademicSettingDto,
        AcademicSettingSummaryDto,
        UpdateAcademicSettingInput,
    ))
)]
pub(crate) struct AcademicSettingsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/academic-settings",
            get(handle_get_settings).patch(handle_update_settings),
        )
        .route(
            "/academic-settings/summary",
            get(handle_get_settings_summary),
        )
}

#[utoipa::path(
    get,
    path = "/academic-settings",
    tag = "Academic Settings",
    responses(
        (status = 200, body = ApiResponse<AcademicSettingDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_settings(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<AcademicSettingDto>, AppError> {
    assert_permissions(&user, &["academic-settings.read"])?;
    Ok(ApiResponse::ok(use_cases::get_settings(&state.pool).await?))
}

#[utoipa::path(
    patch,
    path = "/academic-settings",
    tag = "Academic Settings",
    request_body = UpdateAcademicSettingInput,
    responses(
        (status = 200, body = ApiResponse<AcademicSettingDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_settings(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<UpdateAcademicSettingInput>,
) -> Result<ApiResponse<AcademicSettingDto>, AppError> {
    assert_permissions(&user, &["academic-settings.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_settings(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/academic-settings/summary",
    tag = "Academic Settings Internal",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<AcademicSettingSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_settings_summary(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Option<AcademicSettingSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(use_cases::get_summary(&state.pool).await?))
}
