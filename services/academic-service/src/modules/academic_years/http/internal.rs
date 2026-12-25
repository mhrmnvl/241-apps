use axum::Json;
use axum::extract::{Path, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::AcademicYearIdsRequest;
use crate::modules::academic_years::domain::AcademicYearSummaryDto;
use crate::modules::academic_years::use_cases::crud;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/academic-years/active",
    tag = "Academic Years Internal",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<AcademicYearSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_active_academic_year(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Option<AcademicYearSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::get_active_summary(&state.pool).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/academic-years/list",
    tag = "Academic Years Internal",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<AcademicYearSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_academic_years_internal(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<AcademicYearSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::list_all_summaries(&state.pool).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/academic-years/by-ids",
    tag = "Academic Years Internal",
    request_body = AcademicYearIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<AcademicYearSummaryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_academic_years_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<AcademicYearIdsRequest>,
) -> Result<ApiResponse<Vec<AcademicYearSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::list_summaries_by_ids(&state.pool, &body.ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/academic-years/{id}/summary",
    tag = "Academic Years Internal",
    params(("id" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<AcademicYearSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_academic_year_summary(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Option<AcademicYearSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::get_summary_by_id(&state.pool, id).await?,
    ))
}
