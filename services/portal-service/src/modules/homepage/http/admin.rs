use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::super::domain::{HomepageSectionSettingDto, UpdateHomepageSectionInput};
use super::super::use_cases::sections;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/homepage/sections",
    tag = "Portal Homepage",
    responses(
        (status = 200, body = ApiResponse<Vec<HomepageSectionSettingDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_sections(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<HomepageSectionSettingDto>>, AppError> {
    assert_permissions(&user, &["portal-settings.read"])?;
    Ok(ApiResponse::ok(sections::list_sections(&state).await?))
}

#[utoipa::path(
    patch,
    path = "/portal/homepage/sections/{key}",
    tag = "Portal Homepage",
    params(("key" = String, Path)),
    request_body = UpdateHomepageSectionInput,
    responses(
        (status = 200, body = ApiResponse<HomepageSectionSettingDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_section(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(key): Path<String>,
    Json(input): Json<UpdateHomepageSectionInput>,
) -> Result<ApiResponse<HomepageSectionSettingDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    Ok(ApiResponse::ok(
        sections::update_section(&state, &key, input).await?,
    ))
}
