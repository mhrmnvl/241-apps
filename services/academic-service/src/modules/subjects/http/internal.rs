use axum::Json;
use axum::extract::State;
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;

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
