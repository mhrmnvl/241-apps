use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dtos::{
    CreateStudentScoreRequest, StudentScoreQuery, StudentScoreRosterQuery,
    UpdateStudentScoreRequest,
};
use crate::modules::assessment::models_scores::{StudentScoreDto, StudentScoreRosterDto};
use crate::modules::assessment::use_cases::scores::{self, StudentScoreListFilter};
use crate::modules::assessment::use_cases::scores_roster;
use crate::shared::pagination::LocalPaginationParams;
use crate::state::AssessmentState;

fn query_to_filter(query: StudentScoreQuery) -> (StudentScoreListFilter, LocalPaginationParams) {
    let filter = StudentScoreListFilter {
        enrollment: query.enrollment_id,
        assessment_item: query.assessment_item_id,
        classroom: query.classroom_id,
        semester: query.semester_id,
        student: query.student_id,
    };
    let params = LocalPaginationParams {
        page: query.page,
        limit: query.limit,
    };
    (filter, params)
}

#[utoipa::path(
    get,
    path = "/student-scores",
    tag = "Student Scores",
    params(StudentScoreQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentScoreDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_scores(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<StudentScoreQuery>,
) -> Result<PaginatedResponse<StudentScoreDto>, AppError> {
    assert_permissions(&user, &["student-scores.read"])?;
    let (filter, params) = query_to_filter(query);
    let page = params.normalize();
    let (data, total) = scores::list_scores(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(data, total, page.page, page.limit))
}

#[utoipa::path(
    get,
    path = "/student-scores/me",
    tag = "Student Scores",
    params(StudentScoreQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentScoreDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_my_scores(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<StudentScoreQuery>,
) -> Result<PaginatedResponse<StudentScoreDto>, AppError> {
    assert_permissions(&user, &["student-scores.read-own"])?;
    let (filter, params) = query_to_filter(query);
    let page = params.normalize();
    let (data, total) = scores::list_my_scores(&state, &user, filter, page).await?;
    Ok(PaginatedResponse::new(data, total, page.page, page.limit))
}

#[utoipa::path(
    get,
    path = "/student-scores/roster",
    tag = "Student Scores",
    params(StudentScoreRosterQuery),
    responses(
        (status = 200, body = ApiResponse<StudentScoreRosterDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_roster(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<StudentScoreRosterQuery>,
) -> Result<ApiResponse<StudentScoreRosterDto>, AppError> {
    assert_permissions(&user, &["student-scores.read"])?;
    Ok(ApiResponse::ok(
        scores_roster::get_roster(&state, query.assessment_item_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/student-scores/{id}",
    tag = "Student Scores",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StudentScoreDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_score(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StudentScoreDto>, AppError> {
    assert_permissions(&user, &["student-scores.read"])?;
    Ok(ApiResponse::ok(scores::get_score(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/student-scores",
    tag = "Student Scores",
    request_body = CreateStudentScoreRequest,
    responses(
        (status = 201, body = ApiResponse<StudentScoreDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_score(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<CreateStudentScoreRequest>,
) -> Result<ApiResponse<StudentScoreDto>, AppError> {
    assert_permissions(&user, &["student-scores.create"])?;
    let row = scores::create_score(
        &state,
        body.enrollment_id,
        body.assessment_item_id,
        body.score,
        body.note,
    )
    .await?;
    Ok(ApiResponse::created(row))
}

#[utoipa::path(
    patch,
    path = "/student-scores/{id}",
    tag = "Student Scores",
    params(("id" = Uuid, Path)),
    request_body = UpdateStudentScoreRequest,
    responses(
        (status = 200, body = ApiResponse<StudentScoreDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_score(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateStudentScoreRequest>,
) -> Result<ApiResponse<StudentScoreDto>, AppError> {
    assert_permissions(&user, &["student-scores.update"])?;
    Ok(ApiResponse::ok(
        scores::update_score(&state, id, body.score, body.note).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/student-scores/{id}",
    tag = "Student Scores",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_score(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["student-scores.delete"])?;
    scores::delete_score(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
