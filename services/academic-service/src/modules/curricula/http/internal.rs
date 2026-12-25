use axum::Json;
use axum::extract::State;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use super::dto::PassingScoresRequest;
use crate::modules::curricula::domain::ResolvedPassingScoreDto;
use crate::modules::curricula::use_cases::passing_scores;
use crate::state::AcademicState;

#[utoipa::path(
    post,
    path = "/curriculum-subjects/passing-scores",
    tag = "Curriculum Subjects Internal",
    request_body = PassingScoresRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ResolvedPassingScoreDto>>),
    )
)]
pub(crate) async fn handle_passing_scores(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<PassingScoresRequest>,
) -> Result<ApiResponse<Vec<ResolvedPassingScoreDto>>, AppError> {
    Ok(ApiResponse::ok(
        passing_scores::resolve_passing_scores(&state.pool, &body.queries).await?,
    ))
}
