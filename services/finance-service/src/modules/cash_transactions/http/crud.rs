use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::cash_transactions::dto::{
    CashTransactionDto, CreateCashTransactionRequest, ListCashTransactionsQuery,
    UpdateCashTransactionRequest,
};
use crate::modules::cash_transactions::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-transactions",
    tag = "Finance Cash Transactions",
    params(ListCashTransactionsQuery),
    responses(
        (status = 200, body = PaginatedResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_cash_transactions(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListCashTransactionsQuery>,
) -> Result<PaginatedResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.read"])?;
    let page = use_cases::list::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    get,
    path = "/finance-transactions/{id}",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CashTransactionDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_cash_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.read"])?;
    let tx = use_cases::get::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(tx)).await)
}

#[utoipa::path(
    post,
    path = "/finance-transactions",
    tag = "Finance Cash Transactions",
    request_body = CreateCashTransactionRequest,
    responses(
        (status = 201, body = ApiResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_cash_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateCashTransactionRequest>,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.create"])?;
    let created = use_cases::create::execute(&state, &user, body).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    patch,
    path = "/finance-transactions/{id}",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    request_body = UpdateCashTransactionRequest,
    responses(
        (status = 200, body = ApiResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_cash_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCashTransactionRequest>,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.create"])?;
    let updated = use_cases::update::execute(&state, id, body).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}
