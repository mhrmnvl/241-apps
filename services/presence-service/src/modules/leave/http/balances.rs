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

use super::super::use_cases;
use super::dto::{CreateStudentAbsenceInput, LeaveBalanceDto, LeaveRequestDto};
use crate::shared::error::{PresenceHttpError, PresenceUnprocessableEnvelope};
use crate::state::PresenceState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaveBalanceQuery {
    pub year: Option<i32>,
}

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route(
            "/presence/student-absences",
            post(handle_record_student_absence),
        )
        .route(
            "/presence/leave-balances/me",
            get(handle_get_my_leave_balances),
        )
        .route(
            "/presence/leave-balances/{userId}",
            get(handle_get_user_leave_balances),
        )
}

#[utoipa::path(
    post, path = "/presence/student-absences", tag = "Leave",
    request_body = CreateStudentAbsenceInput,
    responses(
        (status = 201, body = ApiResponse<LeaveRequestDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope), (status = 422, body = PresenceUnprocessableEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_record_student_absence(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateStudentAbsenceInput>,
) -> Result<ApiResponse<LeaveRequestDto>, PresenceHttpError> {
    assert_permissions(&user, &["attendances.manage"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::student_absence::execute(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/leave-balances/me", tag = "Leave", params(LeaveBalanceQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LeaveBalanceDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_leave_balances(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<LeaveBalanceQuery>,
) -> Result<ApiResponse<Vec<LeaveBalanceDto>>, AppError> {
    assert_permissions(&user, &["leave-requests.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::queries::list_balances(&state, user_id, query.year).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/leave-balances/{userId}", tag = "Leave",
    params(("userId" = Uuid, Path), LeaveBalanceQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LeaveBalanceDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_user_leave_balances(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(user_id): Path<Uuid>,
    Query(query): Query<LeaveBalanceQuery>,
) -> Result<ApiResponse<Vec<LeaveBalanceDto>>, AppError> {
    assert_permissions(&user, &["leave-requests.read"])?;
    Ok(ApiResponse::ok(
        use_cases::queries::list_balances(&state, user_id, query.year).await?,
    ))
}
