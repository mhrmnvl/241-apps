mod admin_albums;
mod admin_photos;
mod public;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use super::domain::{
    AddAlbumPhotoInput, AlbumSummaryDto, AlbumVersionInput, CreateAlbumInput,
    GalleryAlbumDetailDto, GalleryAlbumDto, GalleryAlbumListItemDto, GalleryPhotoAdminDto,
    GalleryPhotoDto, PublicGalleryAlbumDetailDto, PublicGalleryPhotosDto, PublishAlbumInput,
    ReorderAlbumPhotosInput, UpdateAlbumInput, UpdateAlbumPhotoInput,
};
use crate::shared::error::UnprocessableEnvelope;
use crate::shared::visibility::ContentStatus;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(
        admin_albums::handle_list_albums,
        admin_albums::handle_get_album,
        admin_albums::handle_create_album,
        admin_albums::handle_update_album,
        admin_albums::handle_publish_album,
        admin_albums::handle_unpublish_album,
        admin_albums::handle_delete_album,
        admin_photos::handle_add_album_photo,
        admin_photos::handle_reorder_album_photos,
        admin_photos::handle_update_album_photo,
        admin_photos::handle_delete_album_photo,
        public::handle_list_public_albums,
        public::handle_get_public_album,
    ),
    components(schemas(
        AlbumSummaryDto,
        GalleryPhotoDto,
        PublicGalleryPhotosDto,
        PublicGalleryAlbumDetailDto,
        GalleryAlbumDto,
        GalleryAlbumListItemDto,
        GalleryPhotoAdminDto,
        GalleryAlbumDetailDto,
        CreateAlbumInput,
        UpdateAlbumInput,
        AddAlbumPhotoInput,
        UpdateAlbumPhotoInput,
        ReorderAlbumPhotosInput,
        PublishAlbumInput,
        AlbumVersionInput,
        ContentStatus,
        UnprocessableEnvelope,
    ))
)]
pub(crate) struct GalleryApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/albums",
            get(admin_albums::handle_list_albums).post(admin_albums::handle_create_album),
        )
        .route(
            "/portal/albums/{id}",
            get(admin_albums::handle_get_album)
                .patch(admin_albums::handle_update_album)
                .delete(admin_albums::handle_delete_album),
        )
        .route(
            "/portal/albums/{id}/photos",
            post(admin_photos::handle_add_album_photo),
        )
        .route(
            "/portal/albums/{id}/photos/order",
            patch(admin_photos::handle_reorder_album_photos),
        )
        .route(
            "/portal/albums/{id}/photos/{photoId}",
            patch(admin_photos::handle_update_album_photo)
                .delete(admin_photos::handle_delete_album_photo),
        )
        .route(
            "/portal/albums/{id}/publish",
            post(admin_albums::handle_publish_album),
        )
        .route(
            "/portal/albums/{id}/unpublish",
            post(admin_albums::handle_unpublish_album),
        )
        .route(
            "/portal/public/albums",
            get(public::handle_list_public_albums),
        )
        .route(
            "/portal/public/albums/{slug}",
            get(public::handle_get_public_album),
        )
}
