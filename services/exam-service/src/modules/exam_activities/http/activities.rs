use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::exam_activities::dtos::{
    AssignActivityClassroomsRequest, AttachActivityPackageRequest, CreateActivityRequest,
    ExamActivityDetailDto, ExamActivityDto, ExamActivityQuery,
};
use crate::modules::exam_activities::use_cases;
use crate::state::ExamState;

const ACTIVITY_READ_PERMS: &[&str] = &[
    "exam-schedules.read",
    "exam-schedules.manage",
    "exam-schedules.manage-all",
    "exam-events.read",
];

#[utoipa::path(
    get,
    path = "/exam-activities",
    tag = "Exam Activities",
    summary = "List the activities of the active semester",
    params(ExamActivityQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ExamActivityDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_activities(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<ExamActivityQuery>,
) -> Result<ApiResponse<Vec<ExamActivityDto>>, AppError> {
    assert_any_permission(&user, ACTIVITY_READ_PERMS)?;
    let rows = use_cases::list_named_activities(&state, &user, query.category).await?;
    Ok(ApiResponse::ok(
        rows.into_iter().map(ExamActivityDto::from).collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/exam-activities",
    tag = "Exam Activities",
    summary = "Create one activity for a grade and its classes",
    request_body = CreateActivityRequest,
    responses(
        (status = 201, body = ApiResponse<ExamActivityDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_activity(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Json(req): Json<CreateActivityRequest>,
) -> Result<ApiResponse<ExamActivityDto>, AppError> {
    assert_permissions(&user, &["exam-schedules.manage"])?;
    let created = use_cases::create_activity(&state, &user, req).await?;
    Ok(ApiResponse::created(ExamActivityDto::from(created)))
}

#[utoipa::path(
    get,
    path = "/exam-activities/{id}",
    tag = "Exam Activities",
    summary = "Get one activity with its classroom schedules",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamActivityDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_activity(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamActivityDetailDto>, AppError> {
    assert_any_permission(&user, ACTIVITY_READ_PERMS)?;
    let detail = use_cases::find_one_activity(&state, &user, id).await?;
    Ok(ApiResponse::ok(ExamActivityDetailDto::from(detail)))
}

#[utoipa::path(
    post,
    path = "/exam-activities/{id}/classrooms",
    tag = "Exam Activities",
    summary = "Create the missing classroom schedules of an activity",
    params(("id" = Uuid, Path)),
    request_body = AssignActivityClassroomsRequest,
    responses(
        (status = 200, body = ApiResponse<ExamActivityDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_assign_classrooms(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<AssignActivityClassroomsRequest>,
) -> Result<ApiResponse<ExamActivityDetailDto>, AppError> {
    assert_permissions(&user, &["exam-schedules.manage"])?;
    let detail = use_cases::assign_classrooms(&state, &user, id, req).await?;
    Ok(ApiResponse::ok(ExamActivityDetailDto::from(detail)))
}

#[utoipa::path(
    post,
    path = "/exam-activities/{id}/package",
    tag = "Exam Activities",
    summary = "Attach an approved package and create the classroom schedules",
    params(("id" = Uuid, Path)),
    request_body = AttachActivityPackageRequest,
    responses(
        (status = 200, body = ApiResponse<ExamActivityDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_attach_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<AttachActivityPackageRequest>,
) -> Result<ApiResponse<ExamActivityDto>, AppError> {
    assert_permissions(&user, &["exam-schedules.manage"])?;
    let updated = use_cases::attach_package(&state, &user, id, req).await?;
    Ok(ApiResponse::ok(ExamActivityDto::from(updated)))
}
