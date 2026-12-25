use axum::Json;
use axum::extract::{Path, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::SemesterIdsRequest;
use crate::modules::semesters::domain::{SemesterContextDto, SemesterSummaryDto};
use crate::modules::semesters::use_cases::crud;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/semesters/active",
    tag = "Semesters Internal",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<SemesterContextDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_active_semester(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Option<SemesterContextDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::get_active_context(&state.pool).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/semesters/list",
    tag = "Semesters Internal",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SemesterContextDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_semesters_internal(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<SemesterContextDto>>, AppError> {
    Ok(ApiResponse::ok(crud::list_all_contexts(&state.pool).await?))
}

#[utoipa::path(
    post,
    path = "/semesters/by-ids",
    tag = "Semesters Internal",
    request_body = SemesterIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SemesterContextDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_semesters_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<SemesterIdsRequest>,
) -> Result<ApiResponse<Vec<SemesterContextDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::list_contexts_by_ids(&state.pool, &body.ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/semesters/by-academic-year/{academicYearId}",
    tag = "Semesters Internal",
    params(("academicYearId" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SemesterContextDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_semesters_by_academic_year(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(academic_year_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<SemesterContextDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::list_contexts_by_academic_year(&state.pool, academic_year_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/semesters/{id}/context",
    tag = "Semesters Internal",
    params(("id" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<SemesterContextDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_semester_context(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Option<SemesterContextDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::get_context_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/semesters/{id}/summary",
    tag = "Semesters Internal",
    params(("id" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<SemesterSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_semester_summary(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Option<SemesterSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::get_summary_by_id(&state.pool, id).await?,
    ))
}
