use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::transfers::dto::{
    CreateFundTransferRequest, FundTransferDto, ListTransfersQuery, VoidTransferRequest,
};
use crate::modules::transfers::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-fund-transfers",
    tag = "Finance Fund Transfers",
    params(ListTransfersQuery),
    responses(
        (status = 200, body = PaginatedResponse<FundTransferDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_fund_transfers(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListTransfersQuery>,
) -> Result<PaginatedResponse<FundTransferDto>, AppError> {
    assert_permissions(&user, &["finance-fund-transfers.read"])?;
    let page = use_cases::list_fund::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    post,
    path = "/finance-fund-transfers",
    tag = "Finance Fund Transfers",
    request_body = CreateFundTransferRequest,
    responses(
        (status = 201, body = ApiResponse<FundTransferDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_fund_transfer(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateFundTransferRequest>,
) -> Result<ApiResponse<FundTransferDto>, AppError> {
    assert_permissions(&user, &["finance-fund-transfers.manage"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::create_fund::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    post,
    path = "/finance-fund-transfers/{id}/void",
    tag = "Finance Fund Transfers",
    params(("id" = Uuid, Path)),
    request_body = VoidTransferRequest,
    responses(
        (status = 200, body = ApiResponse<FundTransferDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_fund_transfer(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<VoidTransferRequest>,
) -> Result<ApiResponse<FundTransferDto>, AppError> {
    assert_permissions(&user, &["finance-fund-transfers.manage"])?;
    let actor_id = user.user_uuid()?;
    let voided = use_cases::void_fund::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(voided)).await)
}
