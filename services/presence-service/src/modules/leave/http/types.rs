use axum::extract::{Path, Query, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::super::use_cases;
use super::dto::{CreateLeaveTypeInput, LeaveTypeDto, UpdateLeaveTypeInput};
use crate::shared::error::{PresenceHttpError, PresenceUnprocessableEnvelope};
use crate::state::PresenceState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListLeaveTypesQuery {
    pub include_inactive: Option<bool>,
}

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route(
            "/presence/leave-types",
            get(handle_list_leave_types).post(handle_create_leave_type),
        )
        .route(
            "/presence/leave-types/{id}",
            patch(handle_update_leave_type).delete(handle_delete_leave_type),
        )
}

#[utoipa::path(
    get, path = "/presence/leave-types", tag = "Leave", params(ListLeaveTypesQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LeaveTypeDto>>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_leave_types(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListLeaveTypesQuery>,
) -> Result<ApiResponse<Vec<LeaveTypeDto>>, AppError> {
    assert_permissions(&user, &["leave-types.read"])?;
    Ok(ApiResponse::ok(
        use_cases::types::list(&state.pool, query.include_inactive.unwrap_or(false)).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/leave-types", tag = "Leave", request_body = CreateLeaveTypeInput,
    responses(
        (status = 201, body = ApiResponse<LeaveTypeDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope),
        (status = 422, body = PresenceUnprocessableEnvelope)
    )
)]
pub(crate) async fn handle_create_leave_type(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateLeaveTypeInput>,
) -> Result<ApiResponse<LeaveTypeDto>, PresenceHttpError> {
    assert_permissions(&user, &["leave-types.create"])?;
    Ok(ApiResponse::created(
        use_cases::types::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch, path = "/presence/leave-types/{id}", tag = "Leave",
    params(("id" = Uuid, Path)), request_body = UpdateLeaveTypeInput,
    responses(
        (status = 200, body = ApiResponse<LeaveTypeDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 422, body = PresenceUnprocessableEnvelope)
    )
)]
pub(crate) async fn handle_update_leave_type(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateLeaveTypeInput>,
) -> Result<ApiResponse<LeaveTypeDto>, PresenceHttpError> {
    assert_permissions(&user, &["leave-types.update"])?;
    Ok(ApiResponse::ok(
        use_cases::types::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete, path = "/presence/leave-types/{id}", tag = "Leave", params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<LeaveTypeDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_leave_type(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LeaveTypeDto>, AppError> {
    assert_permissions(&user, &["leave-types.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::types::soft_delete(&state.pool, id).await?,
    ))
}
