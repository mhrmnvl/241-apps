use axum::extract::{Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::super::domain::{
    HomepageResponseDto, PageMetaDto, PublicMetaQuery, PublicSearchQuery, PublicSearchResponseDto,
    SitemapEntryDto,
};
use super::super::use_cases::{homepage, meta, search, sitemap};
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/homepage",
    tag = "Portal Public Discovery",
    security(()),
    responses(
        (status = 200, body = ApiResponse<HomepageResponseDto>)
    )
)]
pub(crate) async fn handle_get_public_homepage(
    State(state): State<PortalState>,
) -> Result<ApiResponse<HomepageResponseDto>, AppError> {
    Ok(ApiResponse::ok(
        homepage::get_public_homepage(&state).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/portal/public/search",
    tag = "Portal Public Discovery",
    params(PublicSearchQuery),
    security(()),
    responses(
        (status = 200, body = ApiResponse<PublicSearchResponseDto>),
        (status = 400, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_public_search(
    State(state): State<PortalState>,
    Query(query): Query<PublicSearchQuery>,
) -> Result<ApiResponse<PublicSearchResponseDto>, AppError> {
    Ok(ApiResponse::ok(search::search_public(&state, query).await?))
}

#[utoipa::path(
    get,
    path = "/portal/public/meta",
    tag = "Portal Public Discovery",
    params(PublicMetaQuery),
    security(()),
    responses(
        (status = 200, body = ApiResponse<PageMetaDto>),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_public_meta(
    State(state): State<PortalState>,
    Query(query): Query<PublicMetaQuery>,
) -> Result<ApiResponse<PageMetaDto>, AppError> {
    Ok(ApiResponse::ok(
        meta::get_public_meta(&state, query.path.as_deref()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/portal/public/sitemap",
    tag = "Portal Public Discovery",
    security(()),
    responses(
        (status = 200, body = ApiResponse<Vec<SitemapEntryDto>>)
    )
)]
pub(crate) async fn handle_public_sitemap(
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<SitemapEntryDto>>, AppError> {
    Ok(ApiResponse::ok(sitemap::get_sitemap(&state).await?))
}
