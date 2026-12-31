use axum::Router;
use axum::extract::State;
use axum::routing::get;
use service_clients::library::LibraryTitle;
use service_kit::response::ApiResponse;
use utoipa::OpenApi;

use crate::clients::admission_info::PublicAdmissionDto;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(paths(handle_get_public_admission, handle_list_public_library_titles))]
pub(crate) struct OtherAppsApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route("/portal/public/admission", get(handle_get_public_admission))
        .route(
            "/portal/public/library-titles",
            get(handle_list_public_library_titles),
        )
}

#[utoipa::path(
    get,
    path = "/portal/public/admission",
    tag = "Portal Public Other Apps",
    security(()),
    responses((status = 200, body = ApiResponse<PublicAdmissionDto>))
)]
async fn handle_get_public_admission(
    State(state): State<PortalState>,
) -> ApiResponse<PublicAdmissionDto> {
    ApiResponse::ok(state.admission_info.current().await)
}

#[utoipa::path(
    get,
    path = "/portal/public/library-titles",
    tag = "Portal Public Other Apps",
    security(()),
    responses((status = 200, body = ApiResponse<Vec<LibraryTitle>>))
)]
async fn handle_list_public_library_titles(
    State(state): State<PortalState>,
) -> ApiResponse<Vec<LibraryTitle>> {
    ApiResponse::ok(state.library_shelf.titles().await)
}
