use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dtos::{StudentScoreQuery, StudentScoreRosterQuery};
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
    let (data, total) = scores::list_staff_scores(&state, &user, &filter, page).await?;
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
        scores_roster::get_roster(&state, &user, query.assessment_item_id).await?,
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
    Ok(ApiResponse::ok(scores::get_score(&state, &user, id).await?))
}
