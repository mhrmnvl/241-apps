use axum::Json;
use axum::extract::State;
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;

use super::dto::GradeIdsRequest;
use crate::modules::grades::domain::GradeSummaryDto;
use crate::modules::grades::use_cases::grades;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/grades/active",
    tag = "Grades Internal",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<GradeSummaryDto>>),
    )
)]
pub(crate) async fn handle_list_active_grades(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<GradeSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(grades::list_active(&state.pool).await?))
}

#[utoipa::path(
    post,
    path = "/grades/by-ids",
    tag = "Grades Internal",
    request_body = GradeIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<GradeSummaryDto>>),
    )
)]
pub(crate) async fn handle_list_grades_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<GradeIdsRequest>,
) -> Result<ApiResponse<Vec<GradeSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        grades::list_by_ids(&state.pool, &body.ids).await?,
    ))
}
