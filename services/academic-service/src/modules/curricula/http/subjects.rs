use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListCurriculumSubjectsQuery;
use crate::modules::curricula::domain::{
    BulkCreateCurriculumSubjectsInput, BulkCreateCurriculumSubjectsResultDto,
    BulkUpdateCurriculumSubjectsRequest, BulkUpdateCurriculumSubjectsResultDto,
    CreateCurriculumSubjectInput, CurriculumSubjectDto, UpdateCurriculumSubjectInput,
};
use crate::modules::curricula::use_cases::{bulk_update_subjects, subjects};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/curriculum-subjects",
    tag = "Curriculum Subjects",
    params(ListCurriculumSubjectsQuery),
    responses(
        (status = 200, body = PaginatedResponse<CurriculumSubjectDto>),
    )
)]
pub(crate) async fn handle_list_curriculum_subjects(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListCurriculumSubjectsQuery>,
) -> Result<PaginatedResponse<CurriculumSubjectDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let res =
        subjects::list_paged(&state.pool, query.curriculum_id, query.subject_id, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/curriculum-subjects/{id}",
    tag = "Curriculum Subjects",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CurriculumSubjectDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_curriculum_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CurriculumSubjectDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.read"])?;
    Ok(ApiResponse::ok(subjects::get_by_id(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/curriculum-subjects",
    tag = "Curriculum Subjects",
    request_body = CreateCurriculumSubjectInput,
    responses(
        (status = 201, body = ApiResponse<CurriculumSubjectDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_create_curriculum_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateCurriculumSubjectInput>,
) -> Result<ApiResponse<CurriculumSubjectDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.create"])?;
    Ok(ApiResponse::created(
        subjects::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/curriculum-subjects/bulk",
    tag = "Curriculum Subjects",
    request_body = BulkCreateCurriculumSubjectsInput,
    responses(
        (status = 201, body = ApiResponse<BulkCreateCurriculumSubjectsResultDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_bulk_create_curriculum_subjects(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<BulkCreateCurriculumSubjectsInput>,
) -> Result<ApiResponse<BulkCreateCurriculumSubjectsResultDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.create"])?;
    Ok(ApiResponse::created(
        subjects::bulk_create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/curriculum-subjects/bulk",
    tag = "Curriculum Subjects",
    request_body = BulkUpdateCurriculumSubjectsRequest,
    responses(
        (status = 200, body = ApiResponse<BulkUpdateCurriculumSubjectsResultDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_bulk_update_curriculum_subjects(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<BulkUpdateCurriculumSubjectsRequest>,
) -> Result<ApiResponse<BulkUpdateCurriculumSubjectsResultDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.update"])?;
    Ok(ApiResponse::ok(
        bulk_update_subjects::execute(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/curriculum-subjects/{id}",
    tag = "Curriculum Subjects",
    params(("id" = Uuid, Path)),
    request_body = UpdateCurriculumSubjectInput,
    responses(
        (status = 200, body = ApiResponse<CurriculumSubjectDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_update_curriculum_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCurriculumSubjectInput>,
) -> Result<ApiResponse<CurriculumSubjectDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.update"])?;
    Ok(ApiResponse::ok(
        subjects::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/curriculum-subjects/{id}",
    tag = "Curriculum Subjects",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Curriculum subject deleted"),
        (status = 404)
    )
)]
pub(crate) async fn handle_delete_curriculum_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["curriculum-subjects.delete"])?;
    subjects::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
