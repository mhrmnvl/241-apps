use axum::extract::{Path, Query, State};
use axum::http::header::LOCATION;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};

use super::super::domain::{PostDetailDto, PostSummaryDto, PublicPostListQuery};
use super::super::use_cases::public_reads::{self, PublicPostLookup};
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/posts",
    tag = "Portal Public Posts",
    params(PublicPostListQuery),
    security(()),
    responses(
        (status = 200, body = PaginatedResponse<PostSummaryDto>),
        (status = 400, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_public_posts(
    State(state): State<PortalState>,
    Query(query): Query<PublicPostListQuery>,
) -> Result<PaginatedResponse<PostSummaryDto>, AppError> {
    public_reads::list_public_posts(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/public/posts/{type}/{slug}",
    tag = "Portal Public Posts",
    params(("type" = String, Path), ("slug" = String, Path)),
    security(()),
    responses(
        (status = 200, body = ApiResponse<PostDetailDto>),
        (status = 301, description = "Permanent redirect to the latest post slug"),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_public_post(
    State(state): State<PortalState>,
    Path((raw_type, slug)): Path<(String, String)>,
) -> Result<Response, AppError> {
    match public_reads::get_public_post(&state, &raw_type, &slug).await? {
        PublicPostLookup::Found(dto) => Ok(ApiResponse::ok(*dto).into_response()),
        PublicPostLookup::Redirect(location) => {
            let header = HeaderValue::from_str(&location)
                .map_err(|_| AppError::internal("invalid Location redirect"))?;
            Ok((StatusCode::MOVED_PERMANENTLY, [(LOCATION, header)]).into_response())
        }
    }
}

#[utoipa::path(
    get,
    path = "/portal/public/posts/{type}/{slug}/related",
    tag = "Portal Public Posts",
    params(("type" = String, Path), ("slug" = String, Path)),
    security(()),
    responses(
        (status = 200, body = ApiResponse<Vec<PostSummaryDto>>),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_related_posts(
    State(state): State<PortalState>,
    Path((raw_type, slug)): Path<(String, String)>,
) -> Result<ApiResponse<Vec<PostSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        public_reads::get_related_posts(&state, &raw_type, &slug).await?,
    ))
}
