use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::{
    AccountDto, CreateAccountRequest, ListAccountsQuery, SetAccountStatusRequest,
    UpdateAccountRequest,
};
use super::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-accounts",
            get(handle_list_accounts).post(handle_create_account),
        )
        .route(
            "/finance-accounts/{id}/status",
            patch(handle_set_account_status),
        )
        .route(
            "/finance-accounts/{id}",
            patch(handle_update_account).delete(handle_delete_account),
        )
}

#[utoipa::path(
    get,
    path = "/finance-accounts",
    tag = "Finance Accounts (COA)",
    params(ListAccountsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AccountDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_accounts(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListAccountsQuery>,
) -> Result<ApiResponse<Vec<AccountDto>>, AppError> {
    assert_permissions(&user, &["finance-accounts.read"])?;
    let items = use_cases::list::execute(&state, query).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    post,
    path = "/finance-accounts",
    tag = "Finance Accounts (COA)",
    request_body = CreateAccountRequest,
    responses(
        (status = 201, body = ApiResponse<AccountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_account(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateAccountRequest>,
) -> Result<ApiResponse<AccountDto>, AppError> {
    assert_permissions(&user, &["finance-accounts.manage"])?;
    let created = use_cases::create::execute(&state, body).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/finance-accounts/{id}/status",
    tag = "Finance Accounts (COA)",
    params(("id" = Uuid, Path)),
    request_body = SetAccountStatusRequest,
    responses(
        (status = 200, body = ApiResponse<AccountDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_set_account_status(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<SetAccountStatusRequest>,
) -> Result<ApiResponse<AccountDto>, AppError> {
    assert_permissions(&user, &["finance-accounts.manage"])?;
    let updated = use_cases::set_status::execute(&state, id, body.is_active).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    patch,
    path = "/finance-accounts/{id}",
    tag = "Finance Accounts (COA)",
    params(("id" = Uuid, Path)),
    request_body = UpdateAccountRequest,
    responses(
        (status = 200, body = ApiResponse<AccountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_account(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAccountRequest>,
) -> Result<ApiResponse<AccountDto>, AppError> {
    assert_permissions(&user, &["finance-accounts.manage"])?;
    let updated = use_cases::update::execute(&state, id, body).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/finance-accounts/{id}",
    tag = "Finance Accounts (COA)",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Akun berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_account(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["finance-accounts.manage"])?;
    use_cases::delete::execute(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
