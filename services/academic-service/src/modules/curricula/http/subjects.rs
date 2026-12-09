use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListCurriculumSubjectsQuery;
use crate::modules::curricula::domain::{
    BulkCreateCurriculumSubjectsInput, BulkCreateCurriculumSubjectsResultDto,
    CreateCurriculumSubjectInput, CurriculumSubjectDto, UpdateCurriculumSubjectInput,
};
use crate::modules::curricula::use_cases::subjects_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/curriculum-subjects",
    tag = "Curriculum Subjects",
    params(ListCurriculumSubjectsQuery),
    responses(
        (status = 200, body = PaginatedResponse<CurriculumSubjectDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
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
    .normalize();
    let res =
        subjects_uc::list_paged(&state.pool, query.curriculum_id, query.subject_id, page).await?;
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
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_curriculum_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CurriculumSubjectDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.read"])?;
    Ok(ApiResponse::ok(
        subjects_uc::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/curriculum-subjects",
    tag = "Curriculum Subjects",
    request_body = CreateCurriculumSubjectInput,
    responses(
        (status = 201, body = ApiResponse<CurriculumSubjectDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_curriculum_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateCurriculumSubjectInput>,
) -> Result<ApiResponse<CurriculumSubjectDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.create"])?;
    Ok(ApiResponse::created(
        subjects_uc::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/curriculum-subjects/bulk",
    tag = "Curriculum Subjects",
    request_body = BulkCreateCurriculumSubjectsInput,
    responses(
        (status = 201, body = ApiResponse<BulkCreateCurriculumSubjectsResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_create_curriculum_subjects(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<BulkCreateCurriculumSubjectsInput>,
) -> Result<ApiResponse<BulkCreateCurriculumSubjectsResultDto>, AppError> {
    assert_permissions(&user, &["curriculum-subjects.create"])?;
    Ok(ApiResponse::created(
        subjects_uc::bulk_create(&state.pool, input).await?,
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
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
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
        subjects_uc::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/curriculum-subjects/{id}",
    tag = "Curriculum Subjects",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Mata pelajaran kurikulum berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_curriculum_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["curriculum-subjects.delete"])?;
    subjects_uc::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
