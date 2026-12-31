use axum::Json;
use axum::extract::{FromRequest, Multipart, Path, Query, Request, State};
use axum::response::Response;
use serde::Deserialize;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::multipart::UploadFileForm;
use service_kit::response::ApiResponse;
use utoipa::IntoParams;
use uuid::Uuid;

use super::super::domain::{
    AdminSchoolProfileDto, SchoolProfileEditorialDto, SchoolProfileRevision,
};
use super::super::use_cases::{media, mutations, reads};
use crate::modules::files::PortalFileResponseDto;
use crate::shared::upload::{extract_single_file, inline_media_response};
use crate::shared::visibility::MediaVariant;
use crate::state::PortalState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileMediaQuery {
    pub variant: Option<MediaVariant>,
}

#[utoipa::path(
    get,
    path = "/portal/school-profile",
    tag = "Portal School Profile",
    responses(
        (status = 200, body = ApiResponse<AdminSchoolProfileDto>),
    )
)]
pub(crate) async fn handle_get_admin_profile(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<AdminSchoolProfileDto>, AppError> {
    assert_permissions(&user, &["portal-settings.read"])?;
    Ok(ApiResponse::ok(reads::get_admin_profile(&state).await?))
}

#[utoipa::path(
    put,
    path = "/portal/school-profile/draft",
    tag = "Portal School Profile",
    params(SchoolProfileRevision),
    request_body = SchoolProfileEditorialDto,
    responses(
        (status = 200, body = ApiResponse<AdminSchoolProfileDto>),
        (status = 409)
    )
)]
pub(crate) async fn handle_save_draft(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(seen): Query<SchoolProfileRevision>,
    Json(input): Json<SchoolProfileEditorialDto>,
) -> Result<ApiResponse<AdminSchoolProfileDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        mutations::save_draft(&state, actor_id, seen, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/school-profile/publish",
    tag = "Portal School Profile",
    params(SchoolProfileRevision),
    responses(
        (status = 200, body = ApiResponse<AdminSchoolProfileDto>),
        (status = 409)
    )
)]
pub(crate) async fn handle_publish_profile(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(seen): Query<SchoolProfileRevision>,
) -> Result<ApiResponse<AdminSchoolProfileDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        mutations::publish_profile(&state, actor_id, seen).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/school-profile/discard",
    tag = "Portal School Profile",
    params(SchoolProfileRevision),
    responses(
        (status = 200, body = ApiResponse<AdminSchoolProfileDto>),
        (status = 409)
    )
)]
pub(crate) async fn handle_discard_draft(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(seen): Query<SchoolProfileRevision>,
) -> Result<ApiResponse<AdminSchoolProfileDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    Ok(ApiResponse::ok(
        mutations::discard_draft(&state, seen).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/school-profile/images",
    tag = "Portal School Profile",
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<PortalFileResponseDto>),
    )
)]
pub(crate) async fn handle_upload_profile_image(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    request: Request,
) -> Result<ApiResponse<PortalFileResponseDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    let actor_id = user.user_uuid()?;
    let multipart = Multipart::from_request(request, &state)
        .await
        .map_err(|_| AppError::bad_request("INVALID_MULTIPART"))?;
    let (file_name, bytes) = extract_single_file(multipart).await?;
    Ok(ApiResponse::created(
        media::upload_profile_image(&state, actor_id, &file_name, bytes).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/portal/school-profile/media/{fileId}",
    tag = "Portal School Profile",
    params(("fileId" = Uuid, Path), SchoolProfileMediaQuery),
    responses(
        (status = 200, description = "School profile image stream"),
        (status = 404)
    )
)]
pub(crate) async fn handle_stream_profile_media(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(file_id): Path<Uuid>,
    Query(query): Query<SchoolProfileMediaQuery>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["portal-settings.read"])?;
    let _ = query.variant;
    let (bytes, mime_type) = media::read_profile_media(&state, file_id).await?;
    Ok(inline_media_response(bytes, &mime_type))
}
