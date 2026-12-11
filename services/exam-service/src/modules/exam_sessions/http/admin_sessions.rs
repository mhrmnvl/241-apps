use axum::Json;
use axum::extract::{Path, State};
use jiff::Timestamp;
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::dtos::{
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
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_release_session(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<ScheduleSessionDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.release"])?;
    let released = use_cases::admin_recovery::release_session(
        &state,
        &user,
        id,
        &req.reason,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(ScheduleSessionDto::from_session(
        &released, None, None, None,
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
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reopen_session(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<RecoverySessionDto>, ExamError> {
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
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reset_session(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<RecoverySessionDto>, ExamError> {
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
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_extend_session_time(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ExtendSessionTimeRequest>,
) -> Result<ApiResponse<RecoverySessionDto>, ExamError> {
    assert_any_permission(&user, TECH_PERMS)?;
    let extended =
        use_cases::admin_recovery::extend_session_time(&state, &user, id, req.minutes, &req.reason)
            .await?;
    Ok(ApiResponse::ok(RecoverySessionDto::from(extended)))
}
