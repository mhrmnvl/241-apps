use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::cashier_deposits::dto::{
    CashierDepositDetailDto, CashierDepositDto, ListCashierDepositsQuery, ListUnremittedQuery,
    UnremittedCashReceiptDto,
};
use crate::modules::cashier_deposits::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-payments/deposits/unremitted",
    tag = "Finance Cashier Deposits",
    params(ListUnremittedQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<UnremittedCashReceiptDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_unremitted_cash_receipts(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListUnremittedQuery>,
) -> Result<ApiResponse<Vec<UnremittedCashReceiptDto>>, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let rows = use_cases::unremitted::execute(&state, query).await?;
    Ok(ApiResponse::ok(rows))
}

#[utoipa::path(
    get,
    path = "/finance-payments/deposits",
    tag = "Finance Cashier Deposits",
    params(ListCashierDepositsQuery),
    responses(
        (status = 200, body = PaginatedResponse<CashierDepositDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_cashier_deposits(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListCashierDepositsQuery>,
) -> Result<PaginatedResponse<CashierDepositDto>, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let page = use_cases::list::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    get,
    path = "/finance-payments/deposits/{id}",
    tag = "Finance Cashier Deposits",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CashierDepositDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_cashier_deposit(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CashierDepositDetailDto>, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let detail = use_cases::get::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(detail)).await)
}
