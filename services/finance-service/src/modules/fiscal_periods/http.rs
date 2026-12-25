use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::dto::{FiscalPeriodDto, ListFiscalPeriodsQuery, ReopenFiscalPeriodRequest};
use super::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route("/finance-periods", get(handle_list_fiscal_periods))
        .route(
            "/finance-periods/{year}/{month}/close",
            post(handle_close_fiscal_period),
        )
        .route(
            "/finance-periods/{year}/{month}/reopen",
            post(handle_reopen_fiscal_period),
        )
}

#[utoipa::path(
    get,
    path = "/finance-periods",
    tag = "Finance Periods",
    params(ListFiscalPeriodsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<FiscalPeriodDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_fiscal_periods(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListFiscalPeriodsQuery>,
) -> Result<ApiResponse<Vec<FiscalPeriodDto>>, AppError> {
    assert_permissions(&user, &["finance-periods.read"])?;
    let items = use_cases::list::execute(&state, query.year).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(items)).await)
}

#[utoipa::path(
    post,
    path = "/finance-periods/{year}/{month}/close",
    tag = "Finance Periods",
    params(("year" = i32, Path), ("month" = i32, Path)),
    responses(
        (status = 200, body = ApiResponse<FiscalPeriodDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_close_fiscal_period(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path((year, month)): Path<(i32, i32)>,
) -> Result<ApiResponse<FiscalPeriodDto>, AppError> {
    assert_permissions(&user, &["finance-periods.close"])?;
    let actor_id = user.user_uuid()?;
    let closed = use_cases::close::execute(&state, year, month, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(closed)).await)
}

#[utoipa::path(
    post,
    path = "/finance-periods/{year}/{month}/reopen",
    tag = "Finance Periods",
    params(("year" = i32, Path), ("month" = i32, Path)),
    request_body = ReopenFiscalPeriodRequest,
    responses(
        (status = 200, body = ApiResponse<FiscalPeriodDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reopen_fiscal_period(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path((year, month)): Path<(i32, i32)>,
    Json(body): Json<ReopenFiscalPeriodRequest>,
) -> Result<ApiResponse<FiscalPeriodDto>, AppError> {
    assert_permissions(&user, &["finance-periods.reopen"])?;
    let actor_id = user.user_uuid()?;
    let reopened =
        use_cases::reopen::execute(&state, year, month, &body.reopen_reason, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(reopened)).await)
}
