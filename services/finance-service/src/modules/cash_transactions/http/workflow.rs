use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::cash_transactions::dto::{
    ApproveCashTransactionRequest, CashTransactionDto, RejectCashTransactionRequest,
    VoidCashTransactionRequest,
};
use crate::modules::cash_transactions::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    post,
    path = "/finance-transactions/{id}/submit",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_cash_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.submit"])?;
    let actor_id = user.user_uuid()?;
    let submitted = use_cases::submit::execute(&state, id, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(submitted)).await)
}

#[utoipa::path(
    post,
    path = "/finance-transactions/{id}/approve",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    request_body(content = Option<ApproveCashTransactionRequest>, content_type = "application/json"),
    responses(
        (status = 200, body = ApiResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_approve_cash_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.approve"])?;
    let actor_id = user.user_uuid()?;
    let req = parse_optional_approve_body(&body)?;
    let approved = use_cases::approve::execute(&state, id, req, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(approved)).await)
}

#[utoipa::path(
    post,
    path = "/finance-transactions/{id}/reject",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    request_body = RejectCashTransactionRequest,
    responses(
        (status = 200, body = ApiResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reject_cash_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<RejectCashTransactionRequest>,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.approve"])?;
    let actor_id = user.user_uuid()?;
    let rejected = use_cases::reject::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(rejected)).await)
}

#[utoipa::path(
    post,
    path = "/finance-transactions/{id}/void",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    request_body = VoidCashTransactionRequest,
    responses(
        (status = 200, body = ApiResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_cash_transaction(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<VoidCashTransactionRequest>,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.void"])?;
    let actor_id = user.user_uuid()?;
    let voided = use_cases::void::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(voided)).await)
}

fn parse_optional_approve_body(body: &[u8]) -> Result<ApproveCashTransactionRequest, AppError> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(ApproveCashTransactionRequest::default());
    }
    serde_json::from_slice(body).map_err(|_| AppError::unprocessable("INVALID_BODY"))
}
