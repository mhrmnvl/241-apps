use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{
    AdminAlbumListQuery, AlbumVersionInput, CreateAlbumInput, GalleryAlbumDetailDto,
    GalleryAlbumDto, GalleryAlbumListItemDto, PublishAlbumInput, UpdateAlbumInput,
};
use super::super::use_cases::{album_lifecycle, albums};
use crate::shared::error::{PortalHttpError, UnprocessableEnvelope};
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/albums",
    tag = "Portal Gallery",
    params(AdminAlbumListQuery),
    responses(
        (status = 200, body = PaginatedResponse<GalleryAlbumListItemDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_albums(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<AdminAlbumListQuery>,
) -> Result<PaginatedResponse<GalleryAlbumListItemDto>, AppError> {
    assert_permissions(&user, &["portal-albums.read"])?;
    albums::list_admin_albums(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/albums/{id}",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<GalleryAlbumDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_album(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<GalleryAlbumDetailDto>, AppError> {
    assert_permissions(&user, &["portal-albums.read"])?;
    Ok(ApiResponse::ok(albums::get_admin_album(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/portal/albums",
    tag = "Portal Gallery",
    request_body = CreateAlbumInput,
    responses(
        (status = 201, body = ApiResponse<GalleryAlbumDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_album(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateAlbumInput>,
) -> Result<ApiResponse<GalleryAlbumDto>, AppError> {
    assert_permissions(&user, &["portal-albums.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        albums::create_album(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/albums/{id}",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path)),
    request_body = UpdateAlbumInput,
    responses(
        (status = 200, body = ApiResponse<GalleryAlbumDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_album(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateAlbumInput>,
) -> Result<ApiResponse<GalleryAlbumDto>, AppError> {
    assert_permissions(&user, &["portal-albums.update"])?;
    Ok(ApiResponse::ok(
        albums::update_album(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/albums/{id}/publish",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path)),
    request_body = PublishAlbumInput,
    responses(
        (status = 200, body = ApiResponse<GalleryAlbumDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = UnprocessableEnvelope)
    )
)]
pub(crate) async fn handle_publish_album(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PublishAlbumInput>,
) -> Result<ApiResponse<GalleryAlbumDto>, PortalHttpError> {
    assert_permissions(&user, &["portal-albums.publish"])?;
    Ok(ApiResponse::ok(
        album_lifecycle::publish_album(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/albums/{id}/unpublish",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path)),
    request_body = AlbumVersionInput,
    responses(
        (status = 200, body = ApiResponse<GalleryAlbumDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_unpublish_album(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AlbumVersionInput>,
) -> Result<ApiResponse<GalleryAlbumDto>, AppError> {
    assert_permissions(&user, &["portal-albums.publish"])?;
    Ok(ApiResponse::ok(
        album_lifecycle::unpublish_album(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/albums/{id}",
    tag = "Portal Gallery",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Album berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_album(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-albums.delete"])?;
    album_lifecycle::delete_album(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
