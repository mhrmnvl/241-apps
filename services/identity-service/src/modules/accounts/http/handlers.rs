use axum::Json;
use axum::extract::{Query, State};
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use crate::modules::accounts::domain::{
    AccountLookupQuery, AccountLookupResponseDto, AccountLookupsDto,
    AccountProvisionResultResponseDto, ProvisionAccountDto, ResetPasswordEntryDto,
    ResetPasswordsDto,
};
use crate::modules::accounts::use_cases::{lookup, provision, reset_passwords};
use crate::state::IdentityState;

#[utoipa::path(
    post,
    path = "/accounts", operation_id = "provision",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    request_body = ProvisionAccountDto,
    responses(
        (status = 201, body = ApiResponse<AccountProvisionResultResponseDto>),
        (status = 400),
        (status = 401),
        (status = 409)
    )
)]
pub async fn handle_provision(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<ProvisionAccountDto>,
) -> Result<ApiResponse<AccountProvisionResultResponseDto>, AppError> {
    Ok(ApiResponse::created(
        provision::execute(&state.pool, &dto).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/accounts/lookup", operation_id = "lookup",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    params(AccountLookupQuery),
    responses((status = 200, body = ApiResponse<AccountLookupResponseDto>), (status = 401))
)]
pub async fn handle_lookup(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Query(query): Query<AccountLookupQuery>,
) -> Result<ApiResponse<AccountLookupResponseDto>, AppError> {
    let found = lookup::execute(&state.pool, &[query]).await?.pop();
    Ok(ApiResponse::ok(found.ok_or_else(|| {
        AppError::internal("missing account lookup")
    })?))
}

#[utoipa::path(
    post,
    path = "/accounts/lookups", operation_id = "lookups",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    request_body = AccountLookupsDto,
    responses(
        (status = 200, body = ApiResponse<Vec<AccountLookupResponseDto>>),
        (status = 400),
        (status = 401)
    )
)]
pub async fn handle_lookups(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<AccountLookupsDto>,
) -> Result<ApiResponse<Vec<AccountLookupResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        lookup::execute(&state.pool, &dto.accounts).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/accounts/passwords/reset", operation_id = "reset_passwords",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    request_body = ResetPasswordsDto,
    responses(
        (status = 200, body = ApiResponse<Vec<ResetPasswordEntryDto>>),
        (status = 400),
        (status = 401)
    )
)]
pub async fn handle_reset_passwords(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<ResetPasswordsDto>,
) -> Result<Response, AppError> {
    let entries = reset_passwords::execute(&state, &dto.user_ids, dto.actor_id).await?;
    let mut resp = ApiResponse::ok(entries).into_response();
    resp.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(resp)
}
