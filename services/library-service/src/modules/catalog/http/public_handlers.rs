use axum::Router;
use axum::extract::State;
use axum::routing::get;
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;

use crate::modules::catalog::dto::PublicTitleDto;
use crate::modules::catalog::use_cases::manage_titles::list_public_titles;
use crate::state::LibraryState;

pub(super) fn router() -> Router<LibraryState> {
    Router::new().route("/library/public-titles", get(handle_list_public_titles))
}

#[utoipa::path(
    get,
    path = "/library/public-titles",
    tag = "Library Catalog",
    security(("provisioningToken" = [])),
    responses((status = 200, body = ApiResponse<Vec<PublicTitleDto>>))
)]
pub(crate) async fn handle_list_public_titles(
    _token: ProvisioningToken,
    State(state): State<LibraryState>,
) -> Result<ApiResponse<Vec<PublicTitleDto>>, AppError> {
    Ok(ApiResponse::ok(list_public_titles(&state.pool).await?))
}
