use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use utoipa::OpenApi;

use super::dto::{
    AcademicPublicExtracurricularDto, AcademicPublicGradeDto, AcademicPublicSubjectDto,
    AcademicPublicSubjectGroupDto, AcademicPublicSummaryDto, AcademicPublicYearDto,
};
use super::use_cases;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_get_summary),
    components(schemas(
        AcademicPublicYearDto,
        AcademicPublicSubjectDto,
        AcademicPublicSubjectGroupDto,
        AcademicPublicGradeDto,
        AcademicPublicExtracurricularDto,
        AcademicPublicSummaryDto,
    ))
)]
pub(crate) struct AcademicPublicApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new().route("/academic-public/summary", get(handle_get_summary))
}

#[utoipa::path(
    get,
    path = "/academic-public/summary",
    tag = "Academic Public",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<AcademicPublicSummaryDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_summary(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<AcademicPublicSummaryDto>, AppError> {
    Ok(ApiResponse::ok(use_cases::get_summary(&state.pool).await?))
}
