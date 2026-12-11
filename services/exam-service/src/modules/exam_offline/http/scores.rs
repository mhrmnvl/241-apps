use axum::Json;
use axum::body::Bytes;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use jiff::Timestamp;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_offline::dtos::{
    OfflinePublicationCountsDto, OfflineRosterRowDto, OfflineScheduleRowDto,
    RequestOfflinePublicationRequest, SaveOfflineScoreRequest,
};
use crate::modules::exam_offline::use_cases;
use crate::modules::exam_offline::use_cases::roster::{OfflineAccess, load_offline_roster};
use crate::state::ExamState;

use super::{GRADE_PERMS, READ_PERMS};

#[utoipa::path(
    get,
    path = "/exam-offline/schedules",
    operation_id = "list_offline_schedules",
    tag = "Exam Offline",
    summary = "The offline exams the caller may grade, with score counts",
    responses(
        (status = 200, body = ApiResponse<Vec<OfflineScheduleRowDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_schedules(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
) -> Result<ApiResponse<Vec<OfflineScheduleRowDto>>, ExamError> {
    assert_any_permission(&user, READ_PERMS)?;
    let rows = use_cases::list_schedules::list_offline_schedules(&state, &user).await?;
    Ok(ApiResponse::ok(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get,
    path = "/exam-offline/schedules/{id}/roster",
    tag = "Exam Offline",
    summary = "The seated students of an offline exam with their scores",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<OfflineRosterRowDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_roster(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Vec<OfflineRosterRowDto>>, ExamError> {
    assert_any_permission(&user, READ_PERMS)?;
    let roster = load_offline_roster(&state, &user, id, OfflineAccess::Read).await?;
    Ok(ApiResponse::ok(
        roster.rows.into_iter().map(Into::into).collect(),
    ))
}

#[utoipa::path(
    put,
    path = "/exam-offline/schedules/{id}/students/{studentId}",
    tag = "Exam Offline",
    summary = "Enter, change or clear the score of one student",
    params(("id" = Uuid, Path), ("studentId" = Uuid, Path)),
    request_body = SaveOfflineScoreRequest,
    responses(
        (status = 200, body = ApiResponse<OfflineRosterRowDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_score(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((id, student_id)): Path<(Uuid, Uuid)>,
    body: Result<Json<SaveOfflineScoreRequest>, JsonRejection>,
) -> Result<ApiResponse<OfflineRosterRowDto>, ExamError> {
    assert_any_permission(&user, GRADE_PERMS)?;
    let Json(req) =
        body.map_err(|err| ExamError::bad_request(format!("Payload tidak valid: {err}")))?;
    let saved = use_cases::save_score::save_offline_score(
        &state,
        &user,
        id,
        student_id,
        req,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::ok(saved.into()))
}

#[utoipa::path(
    post,
    path = "/exam-offline/schedules/{id}/publish",
    tag = "Exam Offline",
    summary = "Queue the scores of an offline exam for sending to assessment-service",
    params(("id" = Uuid, Path)),
    request_body = RequestOfflinePublicationRequest,
    responses(
        (status = 200, body = ApiResponse<OfflinePublicationCountsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_request_publication(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Result<ApiResponse<OfflinePublicationCountsDto>, ExamError> {
    assert_any_permission(&user, GRADE_PERMS)?;
    let req: RequestOfflinePublicationRequest = if body.is_empty() {
        RequestOfflinePublicationRequest::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|err| ExamError::bad_request(format!("Payload tidak valid: {err}")))?
    };
    let counts = use_cases::request_publish::request_offline_publication(
        &state,
        &user,
        id,
        req.confirm_missing.unwrap_or(false),
    )
    .await?;
    Ok(ApiResponse::ok(counts.into()))
}
