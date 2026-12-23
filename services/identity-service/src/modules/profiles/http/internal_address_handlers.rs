use axum::Json;
use axum::extract::{Path, State};
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::profiles::address_policy::{CreateAddressDto, ProfileAddressResponseDto};
use crate::modules::profiles::repo::batch_repo;
use crate::modules::profiles::use_cases::manage_addresses;
use crate::state::IdentityState;

const MAX_BATCH_USERS: usize = 200;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecordAddressDto {
    pub user_id: Uuid,
    #[serde(flatten)]
    pub address: CreateAddressDto,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BatchAddressLookupDto {
    pub user_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddressesForUserDto {
    pub user_id: String,
    pub addresses: Vec<ProfileAddressResponseDto>,
}

#[utoipa::path(
    get,
    path = "/profiles/by-role/{roleCode}",
    operation_id = "list_user_ids_by_role",
    tag = "Profiles",
    security(("provisioning_token" = [])),
    params(("roleCode" = String, Path, description = "Role code")),
    responses((status = 200, body = ApiResponse<Vec<String>>), (status = 401))
)]
pub async fn list_by_role(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Path(role_code): Path<String>,
) -> Result<ApiResponse<Vec<String>>, AppError> {
    let ids = batch_repo::find_user_ids_by_role(&state.pool, &role_code).await?;
    Ok(ApiResponse::ok(ids))
}

#[utoipa::path(
    post,
    path = "/addresses",
    operation_id = "record_address",
    tag = "Addresses",
    security(("provisioning_token" = [])),
    request_body = RecordAddressDto,
    responses((status = 201, body = ApiResponse<ProfileAddressResponseDto>), (status = 400), (status = 401), (status = 404))
)]
pub async fn record_address(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<RecordAddressDto>,
) -> Result<ApiResponse<ProfileAddressResponseDto>, AppError> {
    let created = manage_addresses::add(&state.pool, dto.user_id, dto.address).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    post,
    path = "/addresses/by-user-ids",
    operation_id = "batch_addresses_by_user_ids",
    tag = "Addresses",
    security(("provisioning_token" = [])),
    request_body = BatchAddressLookupDto,
    responses((status = 200, body = ApiResponse<Vec<AddressesForUserDto>>), (status = 400), (status = 401))
)]
pub async fn batch_addresses(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<BatchAddressLookupDto>,
) -> Result<ApiResponse<Vec<AddressesForUserDto>>, AppError> {
    if dto.user_ids.len() > MAX_BATCH_USERS {
        return Err(AppError::bad_request(
            "Maksimal 200 pengguna dalam satu permintaan",
        ));
    }
    let rows = batch_repo::find_addresses_by_user_ids(&state.pool, &dto.user_ids).await?;
    let data = rows
        .into_iter()
        .map(|(user_id, addresses)| AddressesForUserDto { user_id, addresses })
        .collect();
    Ok(ApiResponse::ok(data))
}
