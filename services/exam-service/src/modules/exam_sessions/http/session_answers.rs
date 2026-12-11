use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use jiff::Timestamp;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::client_gate::parse_device_id_header;
use crate::modules::exam_sessions::dtos::{
    SaveAnswerRequest, SaveAnswersBatchRequest, SaveAnswersBatchResponseDto, SavedAnswerAckDto,
    SubmitSessionRequest, SubmitSessionResponseDto,
};
use crate::modules::exam_sessions::use_cases;
use crate::modules::exam_sessions::use_cases::session_access::SessionActor;
use crate::state::ExamState;

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/answers",
    tag = "Student Exams",
    summary = "Save one answer; replaying a client id is a no-op",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    request_body = SaveAnswerRequest,
    responses(
        (status = 201, body = ApiResponse<SavedAnswerAckDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_answer(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
    Json(req): Json<SaveAnswerRequest>,
) -> Result<ApiResponse<SavedAnswerAckDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let saved =
        use_cases::answers::save_answer(&state, &actor, session_id, req, Timestamp::now()).await?;
    Ok(ApiResponse::created(saved))
}

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/answers/batch",
    tag = "Student Exams",
    summary = "Save a batch of answers; a repeated entry keeps the last one",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    request_body = SaveAnswersBatchRequest,
    responses(
        (status = 200, body = ApiResponse<SaveAnswersBatchResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_answers_batch(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
    Json(req): Json<SaveAnswersBatchRequest>,
) -> Result<ApiResponse<SaveAnswersBatchResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let result = use_cases::answers::save_answers_batch(
        &state,
        &actor,
        session_id,
        req,
        Timestamp::now(),
        false,
    )
    .await?;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    post,
    path = "/student-exams/{sessionId}/submit",
    tag = "Student Exams",
    summary = "Hand in the exam after verifying the answers the server holds; repeating it changes nothing",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    request_body = SubmitSessionRequest,
    responses(
        (status = 200, body = ApiResponse<SubmitSessionResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_session(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
    body: Bytes,
) -> Result<ApiResponse<SubmitSessionResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let req: SubmitSessionRequest = if body.is_empty() {
        SubmitSessionRequest::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|err| ExamError::bad_request(format!("Payload tidak valid: {err}")))?
    };
    let result =
        use_cases::submit::submit_exam_session(&state, &actor, session_id, req, Timestamp::now())
            .await?;
    Ok(ApiResponse::ok(result))
}
