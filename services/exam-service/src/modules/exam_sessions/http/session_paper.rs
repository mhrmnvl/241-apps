use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use jiff::Timestamp;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::client_gate::parse_device_id_header;
use crate::modules::exam_sessions::dtos::{SavedAnswerDto, SessionPaperDto};
use crate::modules::exam_sessions::use_cases;
use crate::modules::exam_sessions::use_cases::session_access::SessionActor;
use crate::state::ExamState;

#[utoipa::path(
    get,
    path = "/student-exams/{sessionId}/questions",
    tag = "Student Exams",
    summary = "The shuffled paper of this session, without keys",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    responses(
        (status = 200, body = ApiResponse<SessionPaperDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_questions(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
) -> Result<ApiResponse<SessionPaperDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let paper =
        use_cases::paper_and_files::get_paper(&state, &actor, session_id, Timestamp::now()).await?;
    Ok(ApiResponse::ok(paper))
}

#[utoipa::path(
    get,
    path = "/student-exams/{sessionId}/answers",
    tag = "Student Exams",
    summary = "The answers saved so far",
    params(
        ("sessionId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    responses(
        (status = 200, body = ApiResponse<Vec<SavedAnswerDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_answers(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<SavedAnswerDto>>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let answers = use_cases::paper_and_files::list_saved_answers(
        &state,
        &actor,
        session_id,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::ok(answers))
}

#[utoipa::path(
    get,
    path = "/student-exams/{sessionId}/files/{fileId}",
    tag = "Student Exams",
    summary = "Stream an image used by the paper of this session",
    params(
        ("sessionId" = Uuid, Path),
        ("fileId" = Uuid, Path),
        ("X-Device-Id" = String, Header, description = "The tablet the session was started on")
    ),
    responses(
        (status = 200, description = "The image bytes", content_type = "image/png"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_session_file(
    user: AuthenticatedUser,
    headers: HeaderMap,
    State(state): State<ExamState>,
    Path((session_id, file_id)): Path<(Uuid, Uuid)>,
) -> Result<Response, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let actor = SessionActor {
        user_id: user.user_uuid()?,
        device_id: parse_device_id_header(&headers)?,
    };
    let (file, stored) = use_cases::paper_and_files::get_session_file(
        &state,
        &actor,
        session_id,
        file_id,
        Timestamp::now(),
    )
    .await?;
    let content_type = HeaderValue::from_str(&file.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let content_len = HeaderValue::from_str(&file.size_bytes.to_string())
        .unwrap_or_else(|_| HeaderValue::from_static("0"));
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_LENGTH, content_len)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, max-age=86400")
        .body(Body::from(stored.bytes))
        .map_err(|err| ExamError::internal(err.to_string()))
}
