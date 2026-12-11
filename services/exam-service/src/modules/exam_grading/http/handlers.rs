use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use jiff::Timestamp;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_grading::dtos::{
    GradeAnswerRequest, GradingItemDto, GradingScheduleDto, GradingScheduleQuery,
    GradingSessionDetailDto, GradingSessionQuery, GradingSessionRowDto,
};
use crate::modules::exam_grading::use_cases;
use crate::state::ExamState;

const READ_PERMS: &[&str] = &[
    "exam-grading.read",
    "exam-grading.read-all",
    "exam-grading.manage-all",
];
const GRADE_PERMS: &[&str] = &["exam-grading.grade", "exam-grading.manage-all"];

#[utoipa::path(
    get,
    path = "/exam-grading/schedules",
    operation_id = "list_grading_schedules",
    tag = "Exam Grading",
    summary = "The exams the caller may grade, with grading counts",
    params(GradingScheduleQuery),
    responses(
        (status = 200, body = PaginatedResponse<GradingScheduleDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_schedules(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<GradingScheduleQuery>,
) -> Result<PaginatedResponse<GradingScheduleDto>, ExamError> {
    assert_any_permission(&user, READ_PERMS)?;
    let page =
        use_cases::list_schedules::list_grading_schedules(&state, &user, query, Timestamp::now())
            .await?;
    Ok(PaginatedResponse::new(
        page.data.into_iter().map(Into::into).collect(),
        page.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/exam-grading/schedules/{scheduleId}/sessions",
    tag = "Exam Grading",
    summary = "The sessions of one exam with their grading state",
    params(("scheduleId" = Uuid, Path), GradingSessionQuery),
    responses(
        (status = 200, body = PaginatedResponse<GradingSessionRowDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_sessions(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(schedule_id): Path<Uuid>,
    Query(query): Query<GradingSessionQuery>,
) -> Result<PaginatedResponse<GradingSessionRowDto>, ExamError> {
    assert_any_permission(&user, READ_PERMS)?;
    let page =
        use_cases::list_sessions::list_grading_sessions(&state, &user, schedule_id, query).await?;
    Ok(PaginatedResponse::new(
        page.data.into_iter().map(Into::into).collect(),
        page.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/exam-grading/schedules/{scheduleId}/sessions/details",
    tag = "Exam Grading",
    summary = "Finished sessions of one exam with answers and keys for batch printing",
    params(("scheduleId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<GradingSessionDetailDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_schedule_details(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(schedule_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<GradingSessionDetailDto>>, ExamError> {
    assert_any_permission(&user, READ_PERMS)?;
    let details =
        use_cases::session_detail::list_schedule_grading_details(&state, &user, schedule_id)
            .await?;
    Ok(ApiResponse::ok(
        details.into_iter().map(Into::into).collect(),
    ))
}

#[utoipa::path(
    get,
    path = "/exam-grading/sessions/{sessionId}",
    tag = "Exam Grading",
    summary = "The short answers and essays of a session to grade",
    params(("sessionId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<GradingSessionDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_session(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(session_id): Path<Uuid>,
) -> Result<ApiResponse<GradingSessionDetailDto>, ExamError> {
    assert_any_permission(&user, READ_PERMS)?;
    let detail = use_cases::session_detail::get_grading_session(&state, &user, session_id).await?;
    Ok(ApiResponse::ok(detail.into()))
}

#[utoipa::path(
    patch,
    path = "/exam-grading/sessions/{sessionId}/answers/{questionId}",
    tag = "Exam Grading",
    summary = "Grade one short answer or essay",
    params(("sessionId" = Uuid, Path), ("questionId" = Uuid, Path)),
    request_body = GradeAnswerRequest,
    responses(
        (status = 200, body = ApiResponse<GradingItemDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_grade_answer(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((session_id, question_id)): Path<(Uuid, Uuid)>,
    body: Result<Json<GradeAnswerRequest>, JsonRejection>,
) -> Result<ApiResponse<GradingItemDto>, ExamError> {
    assert_any_permission(&user, GRADE_PERMS)?;
    let Json(req) =
        body.map_err(|err| ExamError::bad_request(format!("Payload tidak valid: {err}")))?;
    let item = use_cases::grade_answer::grade_answer(
        &state,
        &user,
        session_id,
        question_id,
        req,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::ok(item.into()))
}
