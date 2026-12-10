use axum::Router;
use axum::extract::{FromRequest, Multipart, Path, Query, Request, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::domain::{PortalFileResponseDto, UploadFileForm, UploadFileQuery};
use super::use_cases;
use crate::shared::error::{FileInUseConflictEnvelope, FileUsageReference, PortalHttpError};
use crate::shared::upload::extract_single_file;
use crate::shared::visibility::AppKey;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_upload_file, handle_list_files, handle_delete_file,),
    components(schemas(
        PortalFileResponseDto,
        AppKey,
        UploadFileForm,
        FileInUseConflictEnvelope,
        FileUsageReference,
    ))
)]
pub(crate) struct FilesApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route("/files", get(handle_list_files))
        .route("/files/{id}", delete(handle_delete_file))
}

pub(crate) fn upload_router() -> Router<PortalState> {
    Router::new().route("/files/upload", post(handle_upload_file))
}

#[utoipa::path(
    post,
    path = "/files/upload",
    tag = "Files",
    params(UploadFileQuery),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<PortalFileResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_file(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<UploadFileQuery>,
    request: Request,
) -> Result<ApiResponse<PortalFileResponseDto>, AppError> {
    assert_permissions(&user, &["files.create"])?;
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
    let created = use_cases::upload_portal_file(
        &state,
        &file_name,
        bytes,
        query.app_key,
        query.category_id,
        Some(actor_id),
        true,
    )
    .await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    get,
    path = "/files",
    tag = "Files",
    responses(
        (status = 200, body = ApiResponse<Vec<PortalFileResponseDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_files(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<PortalFileResponseDto>>, AppError> {
    assert_permissions(&user, &["files.read"])?;
    Ok(ApiResponse::ok(use_cases::list_files(&state).await?))
}

#[utoipa::path(
    delete,
    path = "/files/{id}",
    tag = "Files",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "File berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = FileInUseConflictEnvelope)
    )
)]
pub(crate) async fn handle_delete_file(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, PortalHttpError> {
    assert_permissions(&user, &["files.delete"])?;
    use_cases::delete_file(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
