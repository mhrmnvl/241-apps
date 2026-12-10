use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::funds::dto::{
    CreateFundRequest, FundDto, ListFundsQuery, SetFundStatusRequest, UpdateFundRequest,
};
use crate::modules::funds::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-funds",
            get(handle_list_funds).post(handle_create_fund),
        )
        .route("/finance-funds/{id}/status", patch(handle_set_fund_status))
        .route(
            "/finance-funds/{id}",
            patch(handle_update_fund).delete(handle_delete_fund),
        )
}

#[utoipa::path(
    get,
    path = "/finance-funds",
    tag = "Finance Funds",
    params(ListFundsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<FundDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_funds(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListFundsQuery>,
) -> Result<ApiResponse<Vec<FundDto>>, AppError> {
    assert_permissions(&user, &["finance-funds.read"])?;
    let items = use_cases::list_funds::execute(&state, query).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    post,
    path = "/finance-funds",
    tag = "Finance Funds",
    request_body = CreateFundRequest,
    responses(
        (status = 201, body = ApiResponse<FundDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_fund(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateFundRequest>,
) -> Result<ApiResponse<FundDto>, AppError> {
    assert_permissions(&user, &["finance-funds.manage"])?;
    let created = use_cases::create_fund::execute(&state, body).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/finance-funds/{id}/status",
    tag = "Finance Funds",
    params(("id" = Uuid, Path)),
    request_body = SetFundStatusRequest,
    responses(
        (status = 200, body = ApiResponse<FundDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_set_fund_status(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<SetFundStatusRequest>,
) -> Result<ApiResponse<FundDto>, AppError> {
    assert_permissions(&user, &["finance-funds.manage"])?;
    let updated = use_cases::set_fund_status::execute(&state, id, body.is_active).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    patch,
    path = "/finance-funds/{id}",
    tag = "Finance Funds",
    params(("id" = Uuid, Path)),
    request_body = UpdateFundRequest,
    responses(
        (status = 200, body = ApiResponse<FundDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_fund(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateFundRequest>,
) -> Result<ApiResponse<FundDto>, AppError> {
    assert_permissions(&user, &["finance-funds.manage"])?;
    let updated = use_cases::update_fund::execute(&state, id, body).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/finance-funds/{id}",
    tag = "Finance Funds",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Dana berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_fund(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["finance-funds.manage"])?;
    use_cases::delete_fund::execute(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
