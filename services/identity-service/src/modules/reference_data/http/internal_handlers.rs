use axum::Json;
use axum::extract::{Path, State};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use crate::modules::reference_data::domain::{
    BatchIdsDto, BloodTypeResponseDto, RegionCodesDto, RegionNodeResponseDto, ReligionResponseDto,
};
use crate::modules::reference_data::use_cases::{internal_batch, list_regions};
use crate::state::IdentityState;

#[utoipa::path(
    get, path = "/religions/active", operation_id = "list_active_religions", tag = "Religions",
    security(("provisioning_token" = [])),
    responses((status = 200, body = ApiResponse<Vec<ReligionResponseDto>>), (status = 401))
)]
pub async fn handle_get_active_religions(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
) -> Result<ApiResponse<Vec<ReligionResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal_batch::active_religions(&state.pool).await?,
    ))
}

#[utoipa::path(
    post, path = "/religions/by-ids", operation_id = "batch_religions_by_ids", tag = "Religions",
    security(("provisioning_token" = [])), request_body = BatchIdsDto,
    responses((status = 200, body = ApiResponse<Vec<ReligionResponseDto>>), (status = 400), (status = 401))
)]
pub async fn handle_batch_religions_by_ids(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<BatchIdsDto>,
) -> Result<ApiResponse<Vec<ReligionResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal_batch::religions_by_ids(&state.pool, &dto.ids).await?,
    ))
}

#[utoipa::path(
    post, path = "/blood-types/by-ids", operation_id = "batch_blood_types_by_ids", tag = "Blood Types",
    security(("provisioning_token" = [])), request_body = BatchIdsDto,
    responses((status = 200, body = ApiResponse<Vec<BloodTypeResponseDto>>), (status = 400), (status = 401))
)]
pub async fn handle_batch_blood_types_by_ids(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<BatchIdsDto>,
) -> Result<ApiResponse<Vec<BloodTypeResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal_batch::blood_types_by_ids(&state.pool, &dto.ids).await?,
    ))
}

#[utoipa::path(
    get, path = "/regions/provinces", operation_id = "list_region_provinces", tag = "Regions",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<RegionNodeResponseDto>>), (status = 401))
)]
pub async fn handle_get_provinces(
    State(state): State<IdentityState>,
    _user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<RegionNodeResponseDto>>, AppError> {
    Ok(ApiResponse::ok(list_regions::provinces(&state.pool).await?))
}

#[utoipa::path(
    get, path = "/regions/{code}/children", operation_id = "list_region_children", tag = "Regions",
    security(("bearer_auth" = [])),
    params(("code" = String, Path, description = "Parent Kemendagri region code")),
    responses((status = 200, body = ApiResponse<Vec<RegionNodeResponseDto>>), (status = 401))
)]
pub async fn handle_get_region_children(
    State(state): State<IdentityState>,
    _user: AuthenticatedUser,
    Path(code): Path<String>,
) -> Result<ApiResponse<Vec<RegionNodeResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        list_regions::children(&state.pool, &code).await?,
    ))
}

#[utoipa::path(
    post, path = "/regions/by-codes", operation_id = "batch_regions_by_codes", tag = "Regions",
    security(("provisioning_token" = [])), request_body = RegionCodesDto,
    responses((status = 200, body = ApiResponse<Vec<RegionNodeResponseDto>>), (status = 400), (status = 401))
)]
pub async fn handle_batch_regions_by_codes(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<RegionCodesDto>,
) -> Result<ApiResponse<Vec<RegionNodeResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal_batch::regions_by_codes(&state.pool, &dto.codes).await?,
    ))
}
