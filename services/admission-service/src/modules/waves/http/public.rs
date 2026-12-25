use axum::extract::State;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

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
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_active_waves(
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<ActiveWavesResponseDto>, AppError> {
    Ok(ApiResponse::ok(use_cases::active::execute(&state).await?))
}
