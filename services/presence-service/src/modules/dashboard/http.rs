use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::domain::{AttendanceTodayDto, MyPresenceDashboardDto, PendingLeavesDto};
use super::use_cases;
use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route(
            "/presence/dashboard/attendance-today",
            get(handle_attendance_today),
        )
        .route(
            "/presence/dashboard/pending-leaves",
            get(handle_pending_leaves),
        )
        .route("/presence/dashboard/me", get(handle_my_dashboard))
}

#[utoipa::path(
    get, path = "/presence/dashboard/attendance-today", tag = "Dashboard",
    responses(
        (status = 200, body = ApiResponse<AttendanceTodayDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_attendance_today(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
) -> Result<ApiResponse<AttendanceTodayDto>, AppError> {
    assert_permissions(&user, &["presence-records.read"])?;
    Ok(ApiResponse::ok(use_cases::attendance_today(&state).await?))
}

#[utoipa::path(
    get, path = "/presence/dashboard/pending-leaves", tag = "Dashboard",
    responses(
        (status = 200, body = ApiResponse<PendingLeavesDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_pending_leaves(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
) -> Result<ApiResponse<PendingLeavesDto>, AppError> {
    assert_permissions(&user, &["leave-requests.read"])?;
    Ok(ApiResponse::ok(use_cases::pending_leaves(&state).await?))
}

#[utoipa::path(
    get, path = "/presence/dashboard/me", tag = "Dashboard",
    responses(
        (status = 200, body = ApiResponse<MyPresenceDashboardDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_my_dashboard(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
) -> Result<ApiResponse<MyPresenceDashboardDto>, AppError> {
    assert_permissions(&user, &["presence-records.read-own"])?;
    let user_id = user.user_uuid()?;
    let can_read_leaves = assert_permissions(&user, &["leave-requests.read-own"]).is_ok();
    Ok(ApiResponse::ok(
        use_cases::my_dashboard(&state, user_id, can_read_leaves).await?,
    ))
}

#[cfg(test)]
mod tests {
    use utoipa::OpenApi;

    #[derive(OpenApi)]
    #[openapi(paths(
        super::handle_attendance_today,
        super::handle_pending_leaves,
        super::handle_my_dashboard
    ))]
    struct DashboardApiDoc;

    #[test]
    fn dashboard_openapi_paths_compile_cleanly() {
        let doc = DashboardApiDoc::openapi();
        assert_eq!(doc.paths.paths.len(), 3);
        assert!(doc.components.is_some());
    }
}
