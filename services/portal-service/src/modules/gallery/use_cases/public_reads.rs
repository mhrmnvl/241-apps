use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use platform_core::response::{PaginatedResponse, PaginationMeta};
use platform_core::sql::contains_pattern;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::super::domain::{
    AlbumMetaRecord, AlbumSummaryDto, GalleryPhotoDto, PublicAlbumDetailQuery,
    PublicAlbumListQuery, PublicGalleryAlbumDetailDto, PublicGalleryPhotosDto,
};
use super::super::repo::{discovery as discovery_repo, public as public_repo};
use crate::state::PortalState;

#[derive(Serialize, Deserialize)]
struct CachedAlbumPage {
    data: Vec<AlbumSummaryDto>,
    total: i64,
}

#[derive(Serialize, Deserialize)]
struct CachedAlbumDetail {
    album: AlbumSummaryDto,
    photos: Vec<GalleryPhotoDto>,
    total_photos: i64,
}

pub(crate) async fn list_public_albums(
    state: &PortalState,
    query: PublicAlbumListQuery,
) -> Result<PaginatedResponse<AlbumSummaryDto>, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: query.page,
        limit: query.limit.or(Some(24)),
    }
    .validated()?;
    let cache_key = format!("public:albums:list:{page}:{limit}");
    let page_data = state
        .public_cache
        .get_or_load(cache_key, || async {
            let (data, total) =
                public_repo::find_public_albums(&state.pool, Timestamp::now(), limit, offset)
                    .await?;
            Ok::<_, AppError>(CachedAlbumPage { data, total })
        })
        .await?;
    Ok(PaginatedResponse::new(
        page_data.data,
        page_data.total,
        page,
        limit,
    ))
}

pub(crate) async fn get_public_album(
    state: &PortalState,
    slug: &str,
    query: PublicAlbumDetailQuery,
) -> Result<PublicGalleryAlbumDetailDto, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: query.page,
        limit: query.limit.or(Some(24)),
    }
    .validated()?;
    let cache_key = format!("public:albums:detail:{slug}:{page}:{limit}");
    let cached = state
        .public_cache
        .get_or_load(cache_key, || async {
            let now = Timestamp::now();
            let album = public_repo::find_public_album_by_slug(&state.pool, slug, now)
                .await?
                .ok_or_else(|| AppError::not_found("ALBUM_NOT_FOUND"))?;
            let (photos, total_photos) =
                public_repo::find_public_album_photos(&state.pool, album.id, limit, offset).await?;
            Ok::<_, AppError>(CachedAlbumDetail {
                album,
                photos,
                total_photos,
            })
        })
        .await?;

    Ok(PublicGalleryAlbumDetailDto {
        id: cached.album.id,
        title: cached.album.title,
        slug: cached.album.slug,
        description: cached.album.description,
        event_date: cached.album.event_date,
        cover_image_url: cached.album.cover_image_url,
        photo_count: cached.album.photo_count,
        published_at: cached.album.published_at,
        photos: PublicGalleryPhotosDto {
            data: cached.photos,
            meta: PaginationMeta {
                total: cached.total_photos,
                page,
                limit,
            },
        },
    })
}

pub(crate) async fn find_latest_public_albums(
    pool: &PgPool,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<AlbumSummaryDto>, AppError> {
    let bounded = limit.clamp(1, 50);
    discovery_repo::find_latest_public_albums(pool, bounded, now).await
}

pub(crate) async fn search_public_albums(
    pool: &PgPool,
    query: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<AlbumSummaryDto>, AppError> {
    let Some(pattern) = contains_pattern(Some(query)) else {
        return Ok(Vec::new());
    };
    let bounded = limit.clamp(1, 50);
    discovery_repo::search_public_albums(pool, &pattern, bounded, now).await
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(String, Timestamp)>, AppError> {
    discovery_repo::find_visible_for_sitemap(pool, now).await
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    slug: &str,
    now: Timestamp,
) -> Result<Option<AlbumMetaRecord>, AppError> {
    discovery_repo::find_public_meta(pool, slug, now).await
}
