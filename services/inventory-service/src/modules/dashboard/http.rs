use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::middleware::{DEFAULT_BODY_LIMIT_BYTES, body_limit_layer};
use platform_core::response::ApiResponse;

use crate::modules::dashboard::domain::{AssetDashboardDto, LoanDashboardDto};
use crate::modules::dashboard::use_cases;
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/dashboard/assets",
            get(handle_get_asset_dashboard),
        )
        .route("/inventory/dashboard/loans", get(handle_get_loan_dashboard))
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
}

#[utoipa::path(
    get,
    path = "/inventory/dashboard/assets",
    tag = "Inventory Dashboard",
    responses(
        (status = 200, body = ApiResponse<AssetDashboardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_asset_dashboard(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
) -> Result<ApiResponse<AssetDashboardDto>, AppError> {
    assert_permissions(&user, &["inventory-assets.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_asset_dashboard(&state.pool).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/inventory/dashboard/loans",
    tag = "Inventory Dashboard",
    responses(
        (status = 200, body = ApiResponse<LoanDashboardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_loan_dashboard(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
) -> Result<ApiResponse<LoanDashboardDto>, AppError> {
    assert_permissions(&user, &["inventory-loans.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_loan_dashboard(&state.pool, &state.tz).await?,
    ))
}
