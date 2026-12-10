use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::reference_data::domain::InventoryMetadataDto;
use crate::modules::reference_data::use_cases;
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new().route("/inventory/metadata", get(handle_get_metadata))
}

#[utoipa::path(
    get,
    path = "/inventory/metadata",
    tag = "Inventory Reference Data",
    responses(
        (status = 200, body = ApiResponse<InventoryMetadataDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_metadata(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
) -> Result<ApiResponse<InventoryMetadataDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.read"])?;
    Ok(ApiResponse::ok(
        use_cases::metadata::get_metadata(&state.pool).await?,
    ))
}
