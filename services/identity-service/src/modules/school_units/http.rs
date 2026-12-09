use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use crate::modules::school_units::domain::SchoolUnitProfileResponseDto;
use crate::modules::school_units::use_cases::get_school_profile;
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new().route("/school-units/profile", get(get_profile))
}

#[utoipa::path(
    get,
    path = "/school-units/profile",
    tag = "School Unit",
    security(("provisioning_token" = [])),
    responses((status = 200, body = ApiResponse<Option<SchoolUnitProfileResponseDto>>), (status = 401))
)]
pub async fn get_profile(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
) -> Result<ApiResponse<Option<SchoolUnitProfileResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        get_school_profile::execute(&state.pool).await?,
    ))
}
