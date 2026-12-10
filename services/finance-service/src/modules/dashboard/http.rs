use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::dashboard::dto::{DashboardQuery, DashboardResponseDto};
use crate::modules::dashboard::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new().route("/finance-dashboard", get(handle_get_dashboard))
}

#[utoipa::path(
    get,
    path = "/finance-dashboard",
    tag = "Finance Dashboard",
    params(DashboardQuery),
    responses(
        (status = 200, body = ApiResponse<DashboardResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_dashboard(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<DashboardQuery>,
) -> Result<ApiResponse<DashboardResponseDto>, AppError> {
    assert_permissions(&user, &["finance-dashboards.read"])?;
    let summary = use_cases::get_dashboard::execute(&state, query).await?;
    Ok(ApiResponse::ok(DashboardResponseDto::from(summary)))
}
