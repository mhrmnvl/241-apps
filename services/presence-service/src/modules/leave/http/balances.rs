use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::IntoParams;
use uuid::Uuid;

use super::super::dto::{CreateStudentAbsenceInput, LeaveBalanceDto, LeaveRequestDto};
use super::super::use_cases;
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
        (status = 201, body = ApiResponse<LeaveRequestDto>), (status = 404),
        (status = 409),
        (status = 503)
    )
)]
pub(crate) async fn handle_record_student_absence(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateStudentAbsenceInput>,
) -> Result<ApiResponse<LeaveRequestDto>, AppError> {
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
