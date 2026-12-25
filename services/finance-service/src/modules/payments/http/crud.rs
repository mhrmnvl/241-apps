use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::payments::dto::{
    CreatePaymentRequest, ListPaymentsQuery, PaymentReceiptDto, StudentPaymentDto,
};
use crate::modules::payments::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-payments",
    tag = "Finance Payments",
    params(ListPaymentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentPaymentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_payments(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListPaymentsQuery>,
) -> Result<PaginatedResponse<StudentPaymentDto>, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let page = use_cases::list::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    get,
    path = "/finance-payments/{id}",
    tag = "Finance Payments",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StudentPaymentDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_payment(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StudentPaymentDto>, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let payment = use_cases::get::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(payment)).await)
}

#[utoipa::path(
    get,
    path = "/finance-payments/{id}/receipt",
    tag = "Finance Payments",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PaymentReceiptDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_payment_receipt(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PaymentReceiptDto>, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let receipt = use_cases::receipt::execute(&state, id, None).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(receipt)).await)
}

#[utoipa::path(
    post,
    path = "/finance-payments",
    tag = "Finance Payments",
    request_body = CreatePaymentRequest,
    responses(
        (status = 201, body = ApiResponse<StudentPaymentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_payment(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreatePaymentRequest>,
) -> Result<ApiResponse<StudentPaymentDto>, AppError> {
    assert_permissions(&user, &["finance-payments.create"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::create::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}
