use axum::Json;
use axum::extract::State;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use crate::modules::profiles::domain::{
    BatchProfileLookupDto, ProfileNameResponseDto, ProfileSummaryResponseDto,
};
use crate::modules::profiles::use_cases::batch_profiles;
use crate::state::IdentityState;

#[utoipa::path(
    post,
    path = "/profiles/by-ids", operation_id = "batch_profiles",
    tag = "Profiles",
    security(("provisioning_token" = [])),
    request_body = BatchProfileLookupDto,
    responses((status = 200, body = ApiResponse<Vec<ProfileSummaryResponseDto>>), (status = 400), (status = 401))
)]
pub async fn handle_batch_profiles(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<BatchProfileLookupDto>,
) -> Result<ApiResponse<Vec<ProfileSummaryResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        batch_profiles::execute(&state.pool, &dto.user_ids).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/profiles/names", operation_id = "profile_names",
    tag = "Profiles",
    security(("provisioning_token" = [])),
    request_body = BatchProfileLookupDto,
    responses((status = 200, body = ApiResponse<Vec<ProfileNameResponseDto>>), (status = 400), (status = 401))
)]
pub async fn handle_profile_names(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<BatchProfileLookupDto>,
) -> Result<ApiResponse<Vec<ProfileNameResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        batch_profiles::names(&state.pool, &dto.user_ids).await?,
    ))
}
