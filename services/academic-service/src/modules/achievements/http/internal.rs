use axum::Json;
use axum::extract::State;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use crate::modules::achievements::domain::{AchievementDto, AchievementsByEnrollmentsInput};
use crate::modules::achievements::use_cases;
use crate::state::AcademicState;

#[utoipa::path(
    post,
    path = "/achievements/by-enrollments",
    tag = "Achievements Internal",
    request_body = AchievementsByEnrollmentsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<AchievementDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_enrollments(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<AchievementsByEnrollmentsInput>,
) -> Result<ApiResponse<Vec<AchievementDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::by_enrollments(&state.pool, body.semester_id, &body.enrollment_ids).await?,
    ))
}
