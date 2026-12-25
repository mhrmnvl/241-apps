use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::PaginatedResponse;

use crate::modules::circulation::domain::{HistoryListQuery, InventoryHistoryDto};
use crate::modules::circulation::use_cases::list_histories;
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new().route("/inventory/histories", get(handle_list_histories))
}

#[utoipa::path(
    get,
    path = "/inventory/histories",
    tag = "Inventory Circulation",
    params(HistoryListQuery),
    responses(
        (status = 200, body = PaginatedResponse<InventoryHistoryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_histories(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<HistoryListQuery>,
) -> Result<PaginatedResponse<InventoryHistoryDto>, AppError> {
    assert_permissions(&user, &["inventory-loans.read"])?;
    let (items, total, page, limit) = list_histories::execute(&state.pool, query).await?;
    Ok(with_actor_names(&state, PaginatedResponse::new(items, total, page, limit)).await)
}
