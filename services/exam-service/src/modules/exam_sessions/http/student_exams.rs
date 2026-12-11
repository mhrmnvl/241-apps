use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use jiff::Timestamp;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::client_gate::platform_from_headers;
use crate::modules::exam_sessions::dtos::{MyExamDto, StartSessionRequest, StartedSessionDto};
use crate::modules::exam_sessions::use_cases;
use crate::state::ExamState;

#[utoipa::path(
    get,
    path = "/me/exams",
    tag = "Student Exams",
    summary = "The exams of the classroom the student is in",
    responses(
        (status = 200, body = ApiResponse<Vec<MyExamDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_my_exams(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
) -> Result<ApiResponse<Vec<MyExamDto>>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let user_id = user.user_uuid()?;
    let exams = use_cases::list_my_exams::list_my_exams(&state, user_id, Timestamp::now()).await?;
    Ok(ApiResponse::ok(exams))
}

#[utoipa::path(
    post,
    path = "/me/exams/{scheduleId}/sessions",
    tag = "Student Exams",
    summary = "Start the exam, or continue it on the same device, with the access code",
    params(("scheduleId" = Uuid, Path)),
    request_body = StartSessionRequest,
    responses(
        (status = 201, body = ApiResponse<StartedSessionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 429, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_start_session(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(schedule_id): Path<Uuid>,
    Json(req): Json<StartSessionRequest>,
) -> Result<ApiResponse<StartedSessionDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let user_id = user.user_uuid()?;
    let platform = platform_from_headers(&headers);
    let started = use_cases::start_session::start_exam_session(
        &state,
        user_id,
        schedule_id,
        platform,
        req,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(started))
}
