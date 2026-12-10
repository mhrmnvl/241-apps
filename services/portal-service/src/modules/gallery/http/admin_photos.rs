use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{
    AddAlbumPhotoInput, GalleryPhotoAdminDto, ReorderAlbumPhotosInput, UpdateAlbumPhotoInput,
};
use super::super::use_cases::photos;
use crate::state::PortalState;

#[utoipa::path(
    post,
    path = "/portal/albums/{id}/photos",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path)),
    request_body = AddAlbumPhotoInput,
    responses(
        (status = 201, body = ApiResponse<GalleryPhotoAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_add_album_photo(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AddAlbumPhotoInput>,
) -> Result<ApiResponse<GalleryPhotoAdminDto>, AppError> {
    assert_permissions(&user, &["portal-albums.update"])?;
    Ok(ApiResponse::created(
        photos::add_photo(&state, id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/albums/{id}/photos/order",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path)),
    request_body = ReorderAlbumPhotosInput,
    responses(
        (status = 204, description = "Urutan foto diperbarui"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reorder_album_photos(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReorderAlbumPhotosInput>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-albums.update"])?;
    photos::reorder_photos(&state, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    patch,
    path = "/portal/albums/{id}/photos/{photoId}",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path), ("photoId" = Uuid, Path)),
    request_body = UpdateAlbumPhotoInput,
    responses(
        (status = 200, body = ApiResponse<GalleryPhotoAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_album_photo(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path((id, photo_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateAlbumPhotoInput>,
) -> Result<ApiResponse<GalleryPhotoAdminDto>, AppError> {
    assert_permissions(&user, &["portal-albums.update"])?;
    Ok(ApiResponse::ok(
        photos::update_photo(&state, id, photo_id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/albums/{id}/photos/{photoId}",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path), ("photoId" = Uuid, Path)),
    responses(
        (status = 204, description = "Foto album dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_album_photo(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path((id, photo_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-albums.update"])?;
    photos::delete_photo(&state, id, photo_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
