use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::savings::dto::{
    DepositSavingsRequest, ListSavingsAccountsQuery, ListSavingsTransactionsQuery,
    StudentSavingsAccountListResponse, StudentSavingsTransactionDto,
    StudentSavingsTransactionListResponse, VoidSavingsTransactionRequest, WithdrawSavingsRequest,
};
use crate::modules::savings::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route("/finance-savings", get(handle_list_savings_accounts))
        .route(
            "/finance-savings/{userId}/transactions",
            get(handle_list_savings_transactions),
        )
        .route("/finance-savings/deposit", post(handle_deposit_savings))
        .route("/finance-savings/withdraw", post(handle_withdraw_savings))
        .route(
            "/finance-savings/transactions/{id}/void",
            post(handle_void_savings_transaction),
        )
}

#[utoipa::path(
    get,
    path = "/finance-savings",
    tag = "Finance Savings",
    params(ListSavingsAccountsQuery),
    responses(
        (status = 200, body = StudentSavingsAccountListResponse),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_savings_accounts(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListSavingsAccountsQuery>,
) -> Result<StudentSavingsAccountListResponse, AppError> {
    assert_permissions(&user, &["finance-savings.read"])?;
    use_cases::list_accounts::execute(&state, query).await
}

#[utoipa::path(
    get,
    path = "/finance-savings/{userId}/transactions",
    tag = "Finance Savings",
    params(
        ("userId" = Uuid, Path),
        ListSavingsTransactionsQuery
    ),
    responses(
        (status = 200, body = StudentSavingsTransactionListResponse),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_savings_transactions(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(user_id): Path<Uuid>,
    Query(query): Query<ListSavingsTransactionsQuery>,
) -> Result<StudentSavingsTransactionListResponse, AppError> {
    assert_permissions(&user, &["finance-savings.read"])?;
    let page = use_cases::list_transactions::execute(&state, user_id, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    post,
    path = "/finance-savings/deposit",
    tag = "Finance Savings",
    request_body = DepositSavingsRequest,
    responses(
        (status = 201, body = ApiResponse<StudentSavingsTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_deposit_savings(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<DepositSavingsRequest>,
) -> Result<ApiResponse<StudentSavingsTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-savings.transact"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::deposit::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    post,
    path = "/finance-savings/withdraw",
    tag = "Finance Savings",
    request_body = WithdrawSavingsRequest,
    responses(
        (status = 201, body = ApiResponse<StudentSavingsTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_withdraw_savings(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<WithdrawSavingsRequest>,
) -> Result<ApiResponse<StudentSavingsTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-savings.transact"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::withdraw::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    post,
    path = "/finance-savings/transactions/{id}/void",
    tag = "Finance Savings",
    params(("id" = Uuid, Path)),
    request_body = VoidSavingsTransactionRequest,
    responses(
        (status = 200, body = ApiResponse<StudentSavingsTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_savings_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<VoidSavingsTransactionRequest>,
) -> Result<ApiResponse<StudentSavingsTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-savings.void"])?;
    let actor_id = user.user_uuid()?;
    let voided = use_cases::void::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(voided)).await)
}
