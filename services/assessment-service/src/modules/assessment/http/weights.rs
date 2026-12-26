use axum::Json;
use axum::extract::{Query, State};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;

use super::dto::{AssessmentWeightsQuery, ReplaceAssessmentWeightsRequest};
use crate::modules::assessment::domain::WeightEntry;
use crate::modules::assessment::models_items::AssessmentWeightDto;
use crate::modules::assessment::use_cases::weights;
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/assessment-weights",
    tag = "AssessmentWeights",
    params(AssessmentWeightsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AssessmentWeightDto>>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_weights(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AssessmentWeightsQuery>,
) -> Result<ApiResponse<Vec<AssessmentWeightDto>>, AppError> {
    assert_permissions(&user, &["assessment-items.read"])?;
    Ok(ApiResponse::ok(
        weights::get_weights(&state, query.teaching_assignment_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/assessment-weights",
    tag = "AssessmentWeights",
    request_body = ReplaceAssessmentWeightsRequest,
    responses(
        (status = 200, body = ApiResponse<Vec<AssessmentWeightDto>>),
        (status = 404)
    )
)]
pub(crate) async fn handle_replace_weights(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<ReplaceAssessmentWeightsRequest>,
) -> Result<ApiResponse<Vec<AssessmentWeightDto>>, AppError> {
    assert_permissions(&user, &["assessment-items.update"])?;
    let entries: Vec<WeightEntry> = body
        .weights
        .into_iter()
        .map(|row| WeightEntry {
            assessment_type: row.assessment_type,
            weight: row.weight,
        })
        .collect();
    Ok(ApiResponse::ok(
        weights::replace_weights(&state, &user, body.teaching_assignment_id, &entries).await?,
    ))
}
