use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::fee_configs::dto::{
    CreateFeeTypeRequest, FeeTypeDto, ListFeeTypesQuery, UpdateFeeTypeRequest,
};
use crate::modules::fee_configs::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-fee-configs/types",
    tag = "Finance Fee Configs",
    params(ListFeeTypesQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<FeeTypeDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_fee_types(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListFeeTypesQuery>,
) -> Result<ApiResponse<Vec<FeeTypeDto>>, AppError> {
    assert_permissions(&user, &["finance-fee-configs.read"])?;
    let rows = use_cases::list_types::execute(&state, query).await?;
    Ok(ApiResponse::ok(rows))
}

#[utoipa::path(
    post,
    path = "/finance-fee-configs/types",
    tag = "Finance Fee Configs",
    request_body = CreateFeeTypeRequest,
    responses(
        (status = 201, body = ApiResponse<FeeTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_fee_type(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateFeeTypeRequest>,
) -> Result<ApiResponse<FeeTypeDto>, AppError> {
    assert_permissions(&user, &["finance-fee-configs.manage"])?;
    let created = use_cases::create_type::execute(&state, body).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/finance-fee-configs/types/{id}",
    tag = "Finance Fee Configs",
    params(("id" = Uuid, Path)),
    request_body = UpdateFeeTypeRequest,
    responses(
        (status = 200, body = ApiResponse<FeeTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_fee_type(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateFeeTypeRequest>,
) -> Result<ApiResponse<FeeTypeDto>, AppError> {
    assert_permissions(&user, &["finance-fee-configs.manage"])?;
    let updated = use_cases::update_type::execute(&state, id, body).await?;
    Ok(ApiResponse::ok(updated))
}
