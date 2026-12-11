use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::dtos::{
    AccessCodeDto, CreateExamScheduleRequest, ExamScheduleDto, ExamScheduleQuery,
    UpdateExamScheduleRequest,
};
use crate::modules::exam_schedules::use_cases;
use crate::state::ExamState;

#[utoipa::path(
    get,
    path = "/exam-schedules",
    operation_id = "list_exam_schedules",
    tag = "Exam Schedules",
    summary = "List exam schedules",
    params(ExamScheduleQuery),
    responses(
        (status = 200, body = PaginatedResponse<ExamScheduleDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_schedules(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<ExamScheduleQuery>,
) -> Result<PaginatedResponse<ExamScheduleDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.read"])?;
    let page = use_cases::read::list_schedules(&state, &user, query).await?;
    Ok(PaginatedResponse::new(
        page.data.into_iter().map(ExamScheduleDto::from).collect(),
        page.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    post,
    path = "/exam-schedules",
    tag = "Exam Schedules",
    summary = "Schedule a package for a classroom and lock the package",
    request_body = CreateExamScheduleRequest,
    responses(
        (status = 201, body = ApiResponse<ExamScheduleDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_schedule(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Json(req): Json<CreateExamScheduleRequest>,
) -> Result<ApiResponse<ExamScheduleDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.create"])?;
    let created = use_cases::create::create_schedule(&state, &user, req).await?;
    Ok(ApiResponse::created(ExamScheduleDto::from(created)))
}

#[utoipa::path(
    get,
    path = "/exam-schedules/{id}",
    tag = "Exam Schedules",
    summary = "Get an exam schedule",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamScheduleDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_schedule(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamScheduleDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.read"])?;
    let view = use_cases::read::get_schedule(&state, &user, id).await?;
    Ok(ApiResponse::ok(ExamScheduleDto::from(view)))
}

#[utoipa::path(
    patch,
    path = "/exam-schedules/{id}",
    tag = "Exam Schedules",
    summary = "Change the window and duration of a schedule",
    params(("id" = Uuid, Path)),
    request_body = UpdateExamScheduleRequest,
    responses(
        (status = 200, body = ApiResponse<ExamScheduleDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_schedule(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateExamScheduleRequest>,
) -> Result<ApiResponse<ExamScheduleDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.update"])?;
    let updated = use_cases::mutate::update_schedule(&state, &user, id, req).await?;
    Ok(ApiResponse::ok(ExamScheduleDto::from(updated)))
}

#[utoipa::path(
    post,
    path = "/exam-schedules/{id}/cancel",
    tag = "Exam Schedules",
    summary = "Cancel a schedule",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_cancel_schedule(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ExamError> {
    assert_permissions(&user, &["exam-schedules.cancel"])?;
    use_cases::mutate::cancel_schedule(&state, &user, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/exam-schedules/{id}/access-code",
    operation_id = "get_schedule_access_code",
    tag = "Exam Schedules",
    summary = "The access code students enter to start",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AccessCodeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_access_code(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AccessCodeDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.access-code"])?;
    let code = use_cases::access_code::get_access_code(&state, &user, id).await?;
    Ok(ApiResponse::ok(AccessCodeDto::from(code)))
}

#[utoipa::path(
    post,
    path = "/exam-schedules/{id}/access-code/rotate",
    tag = "Exam Schedules",
    summary = "Replace the access code with a new one",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AccessCodeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rotate_access_code(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AccessCodeDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.access-code"])?;
    let code = use_cases::access_code::rotate_access_code(&state, &user, id).await?;
    Ok(ApiResponse::ok(AccessCodeDto::from(code)))
}
