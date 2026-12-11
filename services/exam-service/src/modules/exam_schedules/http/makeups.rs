use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::dtos::{
    AbsenteeDto, AddParticipantsRequest, CreateMakeupRequest, ExamScheduleDto, ParticipantDto,
};
use crate::modules::exam_schedules::use_cases;
use crate::state::ExamState;

const MAKEUP_READ_PERMS: &[&str] = &[
    "exam-grading.read",
    "exam-grading.read-all",
    "exam-grading.manage-all",
    "exam-schedules.manage-all",
    "exam-events.manage",
    "exam-events.read",
];

const MAKEUP_WRITE_PERMS: &[&str] = &[
    "exam-grading.grade",
    "exam-grading.manage-all",
    "exam-schedules.manage-all",
    "exam-events.manage",
];

#[utoipa::path(
    get,
    path = "/exam-schedules/{id}/absentees",
    tag = "Exam Makeups",
    summary = "The students of the classroom who can still sit a makeup",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<AbsenteeDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_absentees(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Vec<AbsenteeDto>>, ExamError> {
    assert_any_permission(&user, MAKEUP_READ_PERMS)?;
    let rows = use_cases::makeups::list_absentees(&state, &user, id).await?;
    Ok(ApiResponse::ok(
        rows.into_iter().map(AbsenteeDto::from).collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/exam-schedules/{id}/makeups",
    tag = "Exam Makeups",
    summary = "Create a makeup of an exam for students who did not sit it",
    params(("id" = Uuid, Path)),
    request_body = CreateMakeupRequest,
    responses(
        (status = 201, body = ApiResponse<ExamScheduleDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_makeup(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateMakeupRequest>,
) -> Result<ApiResponse<ExamScheduleDto>, ExamError> {
    assert_any_permission(&user, MAKEUP_WRITE_PERMS)?;
    let created = use_cases::makeups::create_makeup(&state, &user, id, req).await?;
    Ok(ApiResponse::created(ExamScheduleDto::from(created)))
}

#[utoipa::path(
    get,
    path = "/exam-schedules/{id}/participants",
    tag = "Exam Makeups",
    summary = "The students on a makeup, with live status",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<ParticipantDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_participants(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Vec<ParticipantDto>>, ExamError> {
    assert_any_permission(&user, MAKEUP_READ_PERMS)?;
    let rows = use_cases::participants::get_participants(&state, &user, id).await?;
    Ok(ApiResponse::ok(
        rows.into_iter().map(ParticipantDto::from).collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/exam-schedules/{id}/participants",
    tag = "Exam Makeups",
    summary = "Add students to a makeup",
    params(("id" = Uuid, Path)),
    request_body = AddParticipantsRequest,
    responses(
        (status = 204),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_add_participants(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<AddParticipantsRequest>,
) -> Result<StatusCode, ExamError> {
    assert_any_permission(&user, MAKEUP_WRITE_PERMS)?;
    use_cases::participants::add_participants(&state, &user, id, req.participants).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/exam-schedules/{id}/participants/{studentId}",
    tag = "Exam Makeups",
    summary = "Remove a student who has not started the makeup",
    params(
        ("id" = Uuid, Path),
        ("studentId" = Uuid, Path)
    ),
    responses(
        (status = 204),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_remove_participant(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((id, student_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ExamError> {
    assert_any_permission(&user, MAKEUP_WRITE_PERMS)?;
    use_cases::participants::remove_participant(&state, &user, id, student_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
