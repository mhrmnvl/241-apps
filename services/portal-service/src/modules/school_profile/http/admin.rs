use axum::Json;
use axum::extract::{FromRequest, Multipart, Path, Query, Request, State};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::super::domain::{AdminSchoolProfileDto, SchoolProfileEditorialDto};
use super::super::use_cases::{media, mutations, reads};
use crate::modules::files::{PortalFileResponseDto, UploadFileForm};
use crate::shared::upload::extract_single_file;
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
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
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
    request_body = SchoolProfileEditorialDto,
    responses(
        (status = 200, body = ApiResponse<AdminSchoolProfileDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_draft(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<SchoolProfileEditorialDto>,
) -> Result<ApiResponse<AdminSchoolProfileDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        mutations::save_draft(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/school-profile/publish",
    tag = "Portal School Profile",
    responses(
        (status = 200, body = ApiResponse<AdminSchoolProfileDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_publish_profile(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<AdminSchoolProfileDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        mutations::publish_profile(&state, actor_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/school-profile/discard",
    tag = "Portal School Profile",
    responses(
        (status = 200, body = ApiResponse<AdminSchoolProfileDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_discard_draft(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<AdminSchoolProfileDto>, AppError> {
    assert_permissions(&user, &["portal-settings.update"])?;
    Ok(ApiResponse::ok(mutations::discard_draft(&state).await?))
}

#[utoipa::path(
    post,
    path = "/portal/school-profile/images",
    tag = "Portal School Profile",
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<PortalFileResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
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
        .map_err(|err| {
            AppError::bad_request_code(
                "INVALID_MULTIPART",
                format!("Gagal membaca data multipart: {err}"),
            )
        })?;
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
        (status = 200, description = "Stream gambar profil madrasah"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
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
    media::stream_profile_media(&state, file_id).await
}
