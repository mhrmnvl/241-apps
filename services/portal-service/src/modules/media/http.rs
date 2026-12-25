use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, LOCATION};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use jiff::Timestamp;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use super::domain::{MediaLibraryItemDto, MediaUsageDto, MediaUsageOwnerDto, MediaUsageOwnerType};
use super::use_cases;
use crate::shared::visibility::{MediaUsageKind, MediaVariant};
use crate::state::PortalState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicMediaQuery {
    pub variant: Option<MediaVariant>,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_portal_media,
        handle_get_media_usage,
        handle_redirect_public_media,
    ),
    components(schemas(
        MediaLibraryItemDto,
        MediaUsageDto,
        MediaUsageOwnerDto,
        MediaUsageOwnerType,
        MediaUsageKind,
        MediaVariant,
    ))
)]
pub(crate) struct MediaApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route("/portal/media", get(handle_list_portal_media))
        .route("/portal/media/{fileId}/usage", get(handle_get_media_usage))
        .route(
            "/portal/public/media/{fileId}",
            get(handle_redirect_public_media),
        )
}

#[utoipa::path(
    get,
    path = "/portal/media",
    tag = "Portal Media",
    responses(
        (status = 200, body = ApiResponse<Vec<MediaLibraryItemDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_portal_media(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<MediaLibraryItemDto>>, AppError> {
    assert_permissions(&user, &["portal-posts.read"])?;
    Ok(ApiResponse::ok(use_cases::list_portal_media(&state).await?))
}

#[utoipa::path(
    get,
    path = "/portal/media/{fileId}/usage",
    tag = "Portal Media",
    params(("fileId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<MediaUsageDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_media_usage(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(file_id): Path<Uuid>,
) -> Result<ApiResponse<MediaUsageDto>, AppError> {
    assert_permissions(&user, &["portal-posts.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_media_usage(&state.pool, file_id, Timestamp::now()).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/portal/public/media/{fileId}",
    tag = "Portal Public Media",
    params(("fileId" = Uuid, Path), PublicMediaQuery),
    security(()),
    responses(
        (status = 302, description = "Redirect ke URL presigned S3 media publik"),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_redirect_public_media(
    State(state): State<PortalState>,
    Path(file_id): Path<Uuid>,
    Query(query): Query<PublicMediaQuery>,
) -> Result<Response, AppError> {
    let _ = query.variant;
    let url = use_cases::resolve_public_media_url(&state, file_id, Timestamp::now()).await?;
    let location = HeaderValue::from_str(&url)
        .map_err(|_| AppError::internal("invalid presigned media URL"))?;
    Ok((
        StatusCode::FOUND,
        [
            (LOCATION, location),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response())
}
