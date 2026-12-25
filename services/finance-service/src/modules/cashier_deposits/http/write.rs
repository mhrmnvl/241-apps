use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::cashier_deposits::dto::{
    CashierDepositDto, CreateCashierDepositRequest, RejectCashierDepositRequest,
    UpdateCashierDepositRequest,
};
use crate::modules::cashier_deposits::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    post,
    path = "/finance-payments/deposits",
    tag = "Finance Cashier Deposits",
    request_body = CreateCashierDepositRequest,
    responses(
        (status = 201, body = ApiResponse<CashierDepositDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_cashier_deposit(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateCashierDepositRequest>,
) -> Result<ApiResponse<CashierDepositDto>, AppError> {
    assert_permissions(&user, &["finance-payments.create"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::create::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    patch,
    path = "/finance-payments/deposits/{id}",
    tag = "Finance Cashier Deposits",
    params(("id" = Uuid, Path)),
    request_body = UpdateCashierDepositRequest,
    responses(
        (status = 200, body = ApiResponse<CashierDepositDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_cashier_deposit(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCashierDepositRequest>,
) -> Result<ApiResponse<CashierDepositDto>, AppError> {
    assert_permissions(&user, &["finance-payments.create"])?;
    let actor_id = user.user_uuid()?;
    let updated = use_cases::update::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    post,
    path = "/finance-payments/deposits/{id}/submit",
    tag = "Finance Cashier Deposits",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CashierDepositDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_cashier_deposit(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CashierDepositDto>, AppError> {
    assert_permissions(&user, &["finance-payments.create"])?;
    let actor_id = user.user_uuid()?;
    let submitted = use_cases::submit::execute(&state, id, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(submitted)).await)
}

#[utoipa::path(
    post,
    path = "/finance-payments/deposits/{id}/receive",
    tag = "Finance Cashier Deposits",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CashierDepositDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_receive_cashier_deposit(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CashierDepositDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.approve"])?;
    let actor_id = user.user_uuid()?;
    let received = use_cases::receive::execute(&state, id, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(received)).await)
}

#[utoipa::path(
    post,
    path = "/finance-payments/deposits/{id}/reject",
    tag = "Finance Cashier Deposits",
    params(("id" = Uuid, Path)),
    request_body = RejectCashierDepositRequest,
    responses(
        (status = 200, body = ApiResponse<CashierDepositDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reject_cashier_deposit(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<RejectCashierDepositRequest>,
) -> Result<ApiResponse<CashierDepositDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.approve"])?;
    let actor_id = user.user_uuid()?;
    let rejected = use_cases::reject::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(rejected)).await)
}
