use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use chrono::Utc;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::client_gate::{
    parse_device_id_header, platform_from_headers,
};
use crate::modules::exam_sessions::dtos::{
    RecordSessionEventsRequest, RecordSessionEventsResponseDto, RecordViolationsRequest,
    ResumeSessionRequest, ResumeSessionResponseDto, SessionHeartbeatDto, SessionSuspensionDto,
    SessionSuspensionRequest, ViolationCountDto,
};
use crate::modules::exam_sessions::use_cases;
use crate::modules::exam_sessions::use_cases::session_access::SessionActor;
use crate::state::ExamState;

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/violations",
    tag = "Student Exams",
    summary = "Tell the server how many times the student left the exam; it keeps the highest count and answers with it",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    request_body = RecordViolationsRequest,
    responses(
        (status = 200, body = ApiResponse<ViolationCountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_record_violations(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
    Json(req): Json<RecordViolationsRequest>,
) -> Result<ApiResponse<ViolationCountDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let count =
        use_cases::telemetry::record_violations(&state, &actor, session_id, req.count, Utc::now())
            .await?;
    Ok(ApiResponse::ok(ViolationCountDto {
        violation_count: count,
    }))
}

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/events",
    tag = "Student Exams",
    summary = "Upload the events the app recorded; leaving the app demands a fresh token",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    request_body = RecordSessionEventsRequest,
    responses(
        (status = 200, body = ApiResponse<RecordSessionEventsResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_record_events(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
    Json(req): Json<RecordSessionEventsRequest>,
) -> Result<ApiResponse<RecordSessionEventsResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let result =
        use_cases::telemetry::record_session_events(&state, &actor, session_id, req, Utc::now())
            .await?;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/heartbeat",
    tag = "Student Exams",
    summary = "Keep the session seen and read its lock state",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    responses(
        (status = 200, body = ApiResponse<SessionHeartbeatDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_heartbeat(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
) -> Result<ApiResponse<SessionHeartbeatDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let beat =
        use_cases::heartbeat::session_heartbeat(&state, &actor, session_id, Utc::now()).await?;
    Ok(ApiResponse::ok(beat))
}

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/suspension",
    tag = "Student Exams",
    summary = "Give back the time a phone call took",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    request_body = SessionSuspensionRequest,
    responses(
        (status = 201, body = ApiResponse<SessionSuspensionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_suspension(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
    Json(req): Json<SessionSuspensionRequest>,
) -> Result<ApiResponse<SessionSuspensionDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let win =
        use_cases::suspension::suspend_session(&state, &actor, session_id, req, Utc::now()).await?;
    Ok(ApiResponse::created(win))
}

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/resume",
    tag = "Student Exams",
    summary = "Continue a session after leaving the app, with the current token",
    params(("sessionId" = Uuid, Path)),
    request_body = ResumeSessionRequest,
    responses(
        (status = 200, body = ApiResponse<ResumeSessionResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_resume(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
    Json(req): Json<ResumeSessionRequest>,
) -> Result<ApiResponse<ResumeSessionResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let user_id = user.user_uuid()?;
    let platform = platform_from_headers(&headers);
    let resumed = use_cases::resume::resume_exam_session(
        &state,
        user_id,
        session_id,
        platform,
        req,
        Utc::now(),
    )
    .await?;
    Ok(ApiResponse::ok(resumed))
}
