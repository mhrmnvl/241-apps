use axum::extract::{Path, Query, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::{
    CashAccountDto, CreateCashAccountRequest, ListCashAccountsQuery, SetCashAccountStatusRequest,
    UpdateCashAccountRequest,
};
use super::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-cash-accounts",
            get(handle_list_cash_accounts).post(handle_create_cash_account),
        )
        .route(
            "/finance-cash-accounts/{id}/status",
            patch(handle_set_cash_account_status),
        )
        .route(
            "/finance-cash-accounts/{id}",
            patch(handle_update_cash_account),
        )
}

#[utoipa::path(
    get,
    path = "/finance-cash-accounts",
    tag = "Finance Cash Accounts",
    params(ListCashAccountsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<CashAccountDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_cash_accounts(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListCashAccountsQuery>,
) -> Result<ApiResponse<Vec<CashAccountDto>>, AppError> {
    assert_permissions(&user, &["finance-accounts.read"])?;
    let items = use_cases::list::execute(&state, query).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    post,
    path = "/finance-cash-accounts",
    tag = "Finance Cash Accounts",
    request_body = CreateCashAccountRequest,
    responses(
        (status = 201, body = ApiResponse<CashAccountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_cash_account(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateCashAccountRequest>,
) -> Result<ApiResponse<CashAccountDto>, AppError> {
    assert_permissions(&user, &["finance-accounts.manage"])?;
    let created = use_cases::create::execute(&state, body).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/finance-cash-accounts/{id}/status",
    tag = "Finance Cash Accounts",
    params(("id" = Uuid, Path)),
    request_body = SetCashAccountStatusRequest,
    responses(
        (status = 200, body = ApiResponse<CashAccountDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_set_cash_account_status(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<SetCashAccountStatusRequest>,
) -> Result<ApiResponse<CashAccountDto>, AppError> {
    assert_permissions(&user, &["finance-accounts.manage"])?;
    let updated = use_cases::set_status::execute(&state, id, body.is_active).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    patch,
    path = "/finance-cash-accounts/{id}",
    tag = "Finance Cash Accounts",
    params(("id" = Uuid, Path)),
    request_body = UpdateCashAccountRequest,
    responses(
        (status = 200, body = ApiResponse<CashAccountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_cash_account(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCashAccountRequest>,
) -> Result<ApiResponse<CashAccountDto>, AppError> {
    assert_permissions(&user, &["finance-accounts.manage"])?;
    let updated = use_cases::update::execute(&state, id, body).await?;
    Ok(ApiResponse::ok(updated))
}
