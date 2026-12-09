use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;

use crate::modules::lookups::domain::{
    EmployeeLookupItem, LookupContext, LookupListResponse, StudentLookupItem,
};
use crate::modules::lookups::use_cases::{get_context, search_employees, search_students};
use crate::state::CorrespondenceState;

impl<T: Serialize> IntoResponse for LookupListResponse<T> {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LookupSearchQuery {
    pub search: Option<String>,
    pub limit: Option<usize>,
}

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/lookups/context",
            get(handle_get_lookup_context),
        )
        .route(
            "/correspondence/lookups/students",
            get(handle_search_students),
        )
        .route(
            "/correspondence/lookups/employees",
            get(handle_search_employees),
        )
}

#[utoipa::path(
    get,
    path = "/correspondence/lookups/context",
    tag = "Correspondence Lookups",
    responses(
        (status = 200, body = ApiResponse<LookupContext>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_lookup_context(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
) -> Result<ApiResponse<LookupContext>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-letters.read",
            "correspondence-settings.read",
            "correspondence-incoming.read",
            "correspondence-dispositions.read-own",
            "correspondence-dispositions.read",
        ],
    )?;
    Ok(ApiResponse::ok(get_context::execute(&state).await))
}

#[utoipa::path(
    get,
    path = "/correspondence/lookups/students",
    tag = "Correspondence Lookups",
    params(LookupSearchQuery),
    responses(
        (status = 200, body = LookupListResponse<StudentLookupItem>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_search_students(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<LookupSearchQuery>,
) -> Result<LookupListResponse<StudentLookupItem>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-letters.read",
            "correspondence-letters.create",
            "correspondence-letters.update",
        ],
    )?;
    let (items, degraded) = search_students::execute(&state, query.search, query.limit).await?;
    Ok(LookupListResponse::ok(items, degraded))
}

#[utoipa::path(
    get,
    path = "/correspondence/lookups/employees",
    tag = "Correspondence Lookups",
    params(LookupSearchQuery),
    responses(
        (status = 200, body = LookupListResponse<EmployeeLookupItem>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_search_employees(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<LookupSearchQuery>,
) -> Result<LookupListResponse<EmployeeLookupItem>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-letters.read",
            "correspondence-letters.create",
            "correspondence-letters.update",
            "correspondence-dispositions.manage",
            "correspondence-dispositions.read",
        ],
    )?;
    let (items, degraded) = search_employees::execute(&state, query.search, query.limit).await?;
    Ok(LookupListResponse::ok(items, degraded))
}
