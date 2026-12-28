use axum::Json;
use axum::extract::{Path, State};
use jiff::Timestamp;
use service_kit::access_control::{assert_any_permission, assert_permissions};
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use crate::modules::exam_sessions::dto::{
    ExtendSessionTimeRequest, RecoveryReasonRequest, RecoverySessionDto, ScheduleSessionDto,
};
use crate::modules::exam_sessions::use_cases;
use crate::state::ExamState;

const TECH_PERMS: &[&str] = &["exam-rooms.technician", "exam-rooms.manage-all"];

#[utoipa::path(
    post,
    path = "/exam-sessions/{id}/release",
    tag = "Exam Sessions",
    summary = "Free the device of a session so the student can continue elsewhere",
    params(("id" = Uuid, Path)),
    request_body = RecoveryReasonRequest,
    responses(
        (status = 201, body = ApiResponse<ScheduleSessionDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_release_session(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<ScheduleSessionDto>, AppError> {
    assert_permissions(&user, &[use_cases::release_access::PERM_RELEASE])?;
    let released = use_cases::admin_recovery::release_session(
        &state,
        &user,
        id,
        &req.reason,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(ScheduleSessionDto::from_session(
        &released, None, None, None, true,
    )))
}

#[utoipa::path(
    post,
    path = "/exam-sessions/{id}/reopen",
    tag = "Exam Sessions",
    summary = "Reopen an accidentally handed-in or violation-locked session, keeping its answers",
    params(("id" = Uuid, Path)),
    request_body = RecoveryReasonRequest,
    responses(
        (status = 201, body = ApiResponse<RecoverySessionDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_reopen_session(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<RecoverySessionDto>, AppError> {
    assert_any_permission(&user, TECH_PERMS)?;
    let reopened = use_cases::admin_reopen_reset::reopen_session(
        &state,
        &user,
        id,
        &req.reason,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(RecoverySessionDto::from(reopened)))
}

#[utoipa::path(
    post,
    path = "/exam-sessions/{id}/reset",
    tag = "Exam Sessions",
    summary = "Wipe the answers and restart the session with a fresh shuffle",
    params(("id" = Uuid, Path)),
    request_body = RecoveryReasonRequest,
    responses(
        (status = 201, body = ApiResponse<RecoverySessionDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_reset_session(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<RecoverySessionDto>, AppError> {
    assert_any_permission(&user, TECH_PERMS)?;
    let reset = use_cases::admin_reopen_reset::reset_session(
        &state,
        &user,
        id,
        &req.reason,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(RecoverySessionDto::from(reset)))
}

#[utoipa::path(
    post,
    path = "/exam-sessions/{id}/extend-time",
    tag = "Exam Sessions",
    summary = "Add compensation minutes to one session",
    params(("id" = Uuid, Path)),
    request_body = ExtendSessionTimeRequest,
    responses(
        (status = 200, body = ApiResponse<RecoverySessionDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_extend_session_time(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ExtendSessionTimeRequest>,
) -> Result<ApiResponse<RecoverySessionDto>, AppError> {
    assert_any_permission(&user, TECH_PERMS)?;
    let extended =
        use_cases::admin_recovery::extend_session_time(&state, &user, id, req.minutes, &req.reason)
            .await?;
    Ok(ApiResponse::ok(RecoverySessionDto::from(extended)))
}
