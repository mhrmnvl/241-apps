use axum::extract::State;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;

use crate::modules::waves::dto::ActiveWavesResponseDto;
use crate::modules::waves::use_cases;
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/waves/active",
    tag = "Admission — Public",
    security(()),
    responses(
        (status = 200, body = ApiResponse<ActiveWavesResponseDto>),
        (status = 503)
    )
)]
pub(crate) async fn handle_get_active_waves(
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<ActiveWavesResponseDto>, AppError> {
    Ok(ApiResponse::ok(use_cases::active::execute(&state).await?))
}
