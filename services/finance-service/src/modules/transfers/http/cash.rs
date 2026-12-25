use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::transfers::dto::{
    CashTransferDto, CreateCashTransferRequest, ListTransfersQuery, VoidTransferRequest,
};
use crate::modules::transfers::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-cash-transfers",
    tag = "Finance Cash Transfers",
    params(ListTransfersQuery),
    responses(
        (status = 200, body = PaginatedResponse<CashTransferDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_cash_transfers(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListTransfersQuery>,
) -> Result<PaginatedResponse<CashTransferDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.read"])?;
    let page = use_cases::list_cash::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    post,
    path = "/finance-cash-transfers",
    tag = "Finance Cash Transfers",
    request_body = CreateCashTransferRequest,
    responses(
        (status = 201, body = ApiResponse<CashTransferDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_cash_transfer(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateCashTransferRequest>,
) -> Result<ApiResponse<CashTransferDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.approve"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::create_cash::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    post,
    path = "/finance-cash-transfers/{id}/void",
    tag = "Finance Cash Transfers",
    params(("id" = Uuid, Path)),
    request_body = VoidTransferRequest,
    responses(
        (status = 200, body = ApiResponse<CashTransferDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_cash_transfer(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<VoidTransferRequest>,
) -> Result<ApiResponse<CashTransferDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.void"])?;
    let actor_id = user.user_uuid()?;
    let voided = use_cases::void_cash::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(voided)).await)
}
