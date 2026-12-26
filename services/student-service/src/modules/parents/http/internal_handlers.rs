use axum::extract::{Path, State};
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use crate::modules::parents::domain::ParentOccupationCountDto;
use crate::modules::parents::use_cases;
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/parents/count-by-occupation/{occupationId}",
    tag = "Parents",
    params(("occupationId" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<ParentOccupationCountDto>),
    )
)]
pub(crate) async fn handle_count_by_occupation(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(occupation_id): Path<Uuid>,
) -> Result<ApiResponse<ParentOccupationCountDto>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::count_by_occupation(&state, occupation_id).await?,
    ))
}
