use axum::extract::{Path, State};
use axum::http::header::LOCATION;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::super::domain::{PublicNavItemDto, PublicPageDto};
use super::super::use_cases::public_reads::{self, PublicPageLookup};
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/navigation",
    tag = "Portal Public Pages",
    security(()),
    responses(
        (status = 200, body = ApiResponse<Vec<PublicNavItemDto>>)
    )
)]
pub(crate) async fn handle_list_public_navigation(
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<PublicNavItemDto>>, AppError> {
    Ok(ApiResponse::ok(
        public_reads::list_public_navigation(&state).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/portal/public/pages/{slug}",
    tag = "Portal Public Pages",
    params(("slug" = String, Path)),
    security(()),
    responses(
        (status = 200, body = ApiResponse<PublicPageDto>),
        (status = 301, description = "Permanent redirect to the latest page slug"),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_public_page(
    State(state): State<PortalState>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    match public_reads::get_public_page(&state, &slug).await? {
        PublicPageLookup::Found(dto) => Ok(ApiResponse::ok(*dto).into_response()),
        PublicPageLookup::Redirect(location) => {
            let header = HeaderValue::from_str(&location)
                .map_err(|_| AppError::internal("invalid Location redirect"))?;
            Ok((StatusCode::MOVED_PERMANENTLY, [(LOCATION, header)]).into_response())
        }
    }
}
