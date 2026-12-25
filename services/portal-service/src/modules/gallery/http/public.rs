use axum::extract::{Path, Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};

use super::super::domain::{
    AlbumSummaryDto, PublicAlbumDetailQuery, PublicAlbumListQuery, PublicGalleryAlbumDetailDto,
};
use super::super::use_cases::public_reads;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/albums",
    tag = "Portal Public Gallery",
    params(PublicAlbumListQuery),
    security(()),
    responses(
        (status = 200, body = PaginatedResponse<AlbumSummaryDto>)
    )
)]
pub(crate) async fn handle_list_public_albums(
    State(state): State<PortalState>,
    Query(query): Query<PublicAlbumListQuery>,
) -> Result<PaginatedResponse<AlbumSummaryDto>, AppError> {
    public_reads::list_public_albums(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/public/albums/{slug}",
    tag = "Portal Public Gallery",
    params(("slug" = String, Path), PublicAlbumDetailQuery),
    security(()),
    responses(
        (status = 200, body = ApiResponse<PublicGalleryAlbumDetailDto>),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_public_album(
    State(state): State<PortalState>,
    Path(slug): Path<String>,
    Query(query): Query<PublicAlbumDetailQuery>,
) -> Result<ApiResponse<PublicGalleryAlbumDetailDto>, AppError> {
    Ok(ApiResponse::ok(
        public_reads::get_public_album(&state, &slug, query).await?,
    ))
}
