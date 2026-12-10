use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::super::domain::{LeaveRequestStatus, ListLeaveRequestsFilter};
use super::super::use_cases;
use super::dto::{CreateLeaveRequestInput, LeaveRequestDto, RejectLeaveRequestInput};
use crate::shared::error::{PresenceHttpError, PresenceUnprocessableEnvelope};
use crate::state::PresenceState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListLeaveRequestsQuery {
    pub requester_id: Option<Uuid>,
    pub status: Option<LeaveRequestStatus>,
    pub year: Option<i32>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyLeaveRequestsQuery {
    pub status: Option<LeaveRequestStatus>,
    pub year: Option<i32>,
}

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route(
            "/presence/leave-requests",
            get(handle_list_leave_requests).post(handle_submit_leave_request),
        )
        .route(
            "/presence/leave-requests/me",
            get(handle_get_my_leave_requests),
        )
        .route(
            "/presence/leave-requests/{id}/approve",
            post(handle_approve_leave_request),
        )
        .route(
            "/presence/leave-requests/{id}/reject",
            post(handle_reject_leave_request),
        )
        .route(
            "/presence/leave-requests/{id}/withdraw",
            post(handle_withdraw_leave_request),
        )
}

#[utoipa::path(
    get, path = "/presence/leave-requests", tag = "Leave", params(ListLeaveRequestsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LeaveRequestDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_leave_requests(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListLeaveRequestsQuery>,
) -> Result<ApiResponse<Vec<LeaveRequestDto>>, AppError> {
    assert_permissions(&user, &["leave-requests.read"])?;
    let filter = ListLeaveRequestsFilter {
        requester_id: query.requester_id,
        status: query.status,
        year: query.year,
    };
    Ok(ApiResponse::ok(
        use_cases::queries::list_requests_enriched(&state, filter).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/leave-requests/me", tag = "Leave", params(MyLeaveRequestsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LeaveRequestDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_leave_requests(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<MyLeaveRequestsQuery>,
) -> Result<ApiResponse<Vec<LeaveRequestDto>>, AppError> {
    assert_permissions(&user, &["leave-requests.read-own"])?;
    let filter = ListLeaveRequestsFilter {
        requester_id: Some(user.user_uuid()?),
        status: query.status,
        year: query.year,
    };
    Ok(ApiResponse::ok(
        use_cases::queries::list_requests_enriched(&state, filter).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/leave-requests", tag = "Leave", request_body = CreateLeaveRequestInput,
    responses(
        (status = 201, body = ApiResponse<LeaveRequestDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 422, body = PresenceUnprocessableEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_leave_request(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateLeaveRequestInput>,
) -> Result<ApiResponse<LeaveRequestDto>, PresenceHttpError> {
    assert_permissions(&user, &["leave-requests.create"])?;
    let requester_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::submit::execute(&state, requester_id, input).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/leave-requests/{id}/approve", tag = "Leave", params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<LeaveRequestDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope),
        (status = 422, body = PresenceUnprocessableEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_approve_leave_request(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LeaveRequestDto>, PresenceHttpError> {
    assert_permissions(&user, &["leave-requests.approve"])?;
    let approver_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::approve::execute(&state, approver_id, id).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/leave-requests/{id}/reject", tag = "Leave",
    params(("id" = Uuid, Path)), request_body = RejectLeaveRequestInput,
    responses(
        (status = 200, body = ApiResponse<LeaveRequestDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reject_leave_request(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<RejectLeaveRequestInput>,
) -> Result<ApiResponse<LeaveRequestDto>, AppError> {
    assert_permissions(&user, &["leave-requests.approve"])?;
    let approver_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::decide::reject(&state, approver_id, id, input).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/leave-requests/{id}/withdraw", tag = "Leave", params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<LeaveRequestDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_withdraw_leave_request(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LeaveRequestDto>, AppError> {
    assert_permissions(&user, &["leave-requests.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::decide::withdraw(&state, actor_id, id).await?,
    ))
}
