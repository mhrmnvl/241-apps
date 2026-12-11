use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use platform_core::time::today_jakarta;

use crate::modules::dashboard::repo::{LibraryDashboard, load_dashboard};
use crate::state::LibraryState;

pub(crate) use crate::modules::dashboard::repo::{
    LibraryDashboard as DashboardDto, TopBorrowedTitle,
};

pub(super) fn router() -> Router<LibraryState> {
    Router::new().route("/library/dashboard", get(handle_dashboard))
}

#[utoipa::path(
    get,
    path = "/library/dashboard",
    tag = "Library Dashboard",
    responses((status = 200, body = ApiResponse<LibraryDashboard>))
)]
pub(crate) async fn handle_dashboard(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
) -> Result<ApiResponse<LibraryDashboard>, AppError> {
    assert_permissions(&user, &["library-dashboards.read"])?;
    let data = load_dashboard(&state.pool, today_jakarta(&state.tz)).await?;
    Ok(ApiResponse::ok(data))
}
