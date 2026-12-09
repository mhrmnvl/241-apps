use axum::Json;
use axum::extract::{Path, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use super::dto::GradeIdsRequest;
use crate::modules::grades::domain::GradeSummaryDto;
use crate::modules::grades::use_cases::grades_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/grades/active",
    tag = "Grades Internal",
    responses(
        (status = 200, body = ApiResponse<Vec<GradeSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_active_grades(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<GradeSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(grades_uc::list_active(&state.pool).await?))
}

#[utoipa::path(
    get,
    path = "/grades/levels",
    tag = "Grades Internal",
    responses(
        (status = 200, body = ApiResponse<Vec<i32>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_grade_levels(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<i32>>, AppError> {
    Ok(ApiResponse::ok(grades_uc::list_levels(&state.pool).await?))
}

#[utoipa::path(
    post,
    path = "/grades/by-ids",
    tag = "Grades Internal",
    request_body = GradeIdsRequest,
    responses(
        (status = 200, body = ApiResponse<Vec<GradeSummaryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_grades_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<GradeIdsRequest>,
) -> Result<ApiResponse<Vec<GradeSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        grades_uc::list_by_ids(&state.pool, &body.ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/grades/by-level/{level}",
    tag = "Grades Internal",
    params(("level" = i32, Path)),
    responses(
        (status = 200, body = ApiResponse<Option<GradeSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_grade_by_level(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(level): Path<i32>,
) -> Result<ApiResponse<Option<GradeSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        grades_uc::get_by_level(&state.pool, level).await?,
    ))
}
