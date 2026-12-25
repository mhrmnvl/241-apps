use axum::Json;
use axum::extract::State;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use super::dto::SubjectIdsRequest;
use crate::modules::subjects::domain::SubjectSummaryDto;
use crate::modules::subjects::use_cases;
use crate::state::AcademicState;

#[utoipa::path(
    post,
    path = "/subjects/by-ids",
    tag = "Subjects Internal",
    request_body = SubjectIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SubjectSummaryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_subjects_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<SubjectIdsRequest>,
) -> Result<ApiResponse<Vec<SubjectSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::list_by_ids(&state.pool, &body.ids).await?,
    ))
}
