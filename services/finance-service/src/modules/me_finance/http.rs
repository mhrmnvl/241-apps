use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::bills::dto::StudentBillDto;
use crate::modules::me_finance::dto::{
    MeBillsQuery, MeFinanceSummaryDto, MePaymentsQuery, MeSavingsListResponse, MeSavingsQuery,
};
use crate::modules::me_finance::use_cases;
use crate::modules::payments::dto::{PaymentReceiptDto, StudentPaymentDto};
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route("/me/finance/summary", get(handle_me_finance_summary))
        .route("/me/finance/bills", get(handle_list_me_bills))
        .route("/me/finance/payments", get(handle_list_me_payments))
        .route(
            "/me/finance/payments/{id}/receipt",
            get(handle_get_me_payment_receipt),
        )
        .route("/me/finance/savings", get(handle_get_me_savings))
}

#[utoipa::path(
    get,
    path = "/me/finance/summary",
    tag = "My Finance (Student Self-Service)",
    responses(
        (status = 200, body = ApiResponse<MeFinanceSummaryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_me_finance_summary(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
) -> Result<ApiResponse<MeFinanceSummaryDto>, AppError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let user_id = user.user_uuid()?;
    let summary = use_cases::summary::execute(&state, user_id).await?;
    Ok(ApiResponse::ok(summary))
}

#[utoipa::path(
    get,
    path = "/me/finance/bills",
    tag = "My Finance (Student Self-Service)",
    params(MeBillsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentBillDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_me_bills(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<MeBillsQuery>,
) -> Result<PaginatedResponse<StudentBillDto>, AppError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let user_id = user.user_uuid()?;
    use_cases::bills::execute(&state, user_id, query).await
}

#[utoipa::path(
    get,
    path = "/me/finance/payments",
    tag = "My Finance (Student Self-Service)",
    params(MePaymentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentPaymentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_me_payments(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<MePaymentsQuery>,
) -> Result<PaginatedResponse<StudentPaymentDto>, AppError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let user_id = user.user_uuid()?;
    use_cases::payments::execute(&state, user_id, query).await
}

#[utoipa::path(
    get,
    path = "/me/finance/payments/{id}/receipt",
    tag = "My Finance (Student Self-Service)",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PaymentReceiptDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_me_payment_receipt(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PaymentReceiptDto>, AppError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let user_id = user.user_uuid()?;
    let receipt = use_cases::receipt::execute(&state, id, user_id).await?;
    Ok(ApiResponse::ok(receipt))
}

#[utoipa::path(
    get,
    path = "/me/finance/savings",
    tag = "My Finance (Student Self-Service)",
    params(MeSavingsQuery),
    responses(
        (status = 200, body = MeSavingsListResponse),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_me_savings(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<MeSavingsQuery>,
) -> Result<MeSavingsListResponse, AppError> {
    assert_permissions(&user, &["finance-savings.read-own"])?;
    let user_id = user.user_uuid()?;
    use_cases::savings::execute(&state, user_id, query).await
}
