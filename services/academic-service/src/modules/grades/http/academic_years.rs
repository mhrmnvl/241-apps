use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListGradeAcademicYearsQuery;
use crate::modules::grades::domain::{AssignCurriculumInput, GradeAcademicYearDto};
use crate::modules::grades::use_cases::grade_years_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/grade-academic-years",
    tag = "Grade Academic Years",
    params(ListGradeAcademicYearsQuery),
    responses(
        (status = 200, body = PaginatedResponse<GradeAcademicYearDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_grade_academic_years(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListGradeAcademicYearsQuery>,
) -> Result<PaginatedResponse<GradeAcademicYearDto>, AppError> {
    assert_permissions(&user, &["curricula.read"])?;
    let rows = grade_years_uc::list_all(&state.pool, query.academic_year_id).await?;
    let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    Ok(PaginatedResponse::new(rows, total, 1, total.max(10)))
}

#[utoipa::path(
    post,
    path = "/grade-academic-years",
    tag = "Grade Academic Years",
    request_body = AssignCurriculumInput,
    responses(
        (status = 201, body = ApiResponse<GradeAcademicYearDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_assign_curriculum(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<AssignCurriculumInput>,
) -> Result<ApiResponse<GradeAcademicYearDto>, AppError> {
    assert_permissions(&user, &["curricula.update"])?;
    Ok(ApiResponse::created(
        grade_years_uc::assign(&state.pool, &input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/grade-academic-years/{id}",
    tag = "Grade Academic Years",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Pemetaan kurikulum tingkat berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_grade_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["curricula.update"])?;
    grade_years_uc::remove(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
