use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::{ClassroomIdsRequest, InternalClassroomListQuery, InternalGradeLevelsQuery};
use crate::modules::classrooms::domain::{ClassroomDetailDto, GradeLevelRefDto};
use crate::modules::classrooms::use_cases::internal;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/classrooms/list",
    tag = "Classrooms Internal",
    params(InternalClassroomListQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ClassroomDetailDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classrooms_internal(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<InternalClassroomListQuery>,
) -> Result<ApiResponse<Vec<ClassroomDetailDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_active_details(&state.pool, query.academic_year_id, query.grade_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/classrooms/grade-levels",
    operation_id = "handle_list_classroom_grade_levels",
    tag = "Classrooms Internal",
    params(InternalGradeLevelsQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<GradeLevelRefDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_grade_levels(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<InternalGradeLevelsQuery>,
) -> Result<ApiResponse<Vec<GradeLevelRefDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_grade_levels(&state.pool, query.academic_year_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/classrooms/by-ids",
    tag = "Classrooms Internal",
    request_body = ClassroomIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ClassroomDetailDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classrooms_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<ClassroomIdsRequest>,
) -> Result<ApiResponse<Vec<ClassroomDetailDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_details_by_ids(&state.pool, &body.ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/classrooms/by-academic-year/{academicYearId}",
    tag = "Classrooms Internal",
    params(("academicYearId" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ClassroomDetailDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classrooms_by_academic_year(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(academic_year_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<ClassroomDetailDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_details_by_academic_year(&state.pool, academic_year_id).await?,
    ))
}
