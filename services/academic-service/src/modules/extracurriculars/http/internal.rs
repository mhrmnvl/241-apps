use axum::extract::{Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use super::dto::ExtracurricularSemesterQuery;
use crate::modules::extracurriculars::domain::ExtracurricularRosterDto;
use crate::modules::extracurriculars::use_cases::crud;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/extracurriculars/rosters",
    tag = "Extracurriculars Internal",
    params(ExtracurricularSemesterQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ExtracurricularRosterDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rosters(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<ExtracurricularSemesterQuery>,
) -> Result<ApiResponse<Vec<ExtracurricularRosterDto>>, AppError> {
    Ok(ApiResponse::ok(
        crud::rosters(&state.pool, query.semester_id).await?,
    ))
}
