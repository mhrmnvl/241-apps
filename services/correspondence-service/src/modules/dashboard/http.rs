use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;

use crate::modules::dashboard::domain::DashboardSummary;
use crate::modules::dashboard::use_cases;
use crate::state::CorrespondenceState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardQuery {
    pub year: Option<i32>,
}

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new().route("/correspondence/dashboard", get(handle_get_dashboard))
}

#[utoipa::path(
    get,
    path = "/correspondence/dashboard",
    tag = "Correspondence Dashboard",
    params(DashboardQuery),
    responses(
        (status = 200, body = ApiResponse<DashboardSummary>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_dashboard(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<DashboardQuery>,
) -> Result<ApiResponse<DashboardSummary>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-letters.read",
            "correspondence-incoming.read",
            "correspondence-dispositions.read",
            "correspondence-dispositions.read-own",
        ],
    )?;
    let summary = use_cases::execute(&state, query.year).await?;
    Ok(ApiResponse::ok(summary))
}
