use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::downloads::dto::{
    DownloadAdminDto, DownloadMultipartForm, ReorderDownloadsRequest,
};
use crate::modules::downloads::use_cases;
use crate::modules::downloads::use_cases::create::CreateDownloadInput;
use crate::modules::downloads::use_cases::update::UpdateDownloadInput;
use crate::shared::upload::{extract_multipart_parts, map_multipart_rejection};
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/downloads",
    tag = "Admission — Downloads",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<DownloadAdminDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_downloads(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<Vec<DownloadAdminDto>>, AppError> {
    assert_permissions(&user, &["admission-downloads.read"])?;
    Ok(ApiResponse::ok(use_cases::list::all(&state).await?))
}

#[utoipa::path(
    post,
    path = "/admissions/downloads",
    tag = "Admission — Downloads",
    request_body(content = DownloadMultipartForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<DownloadAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_download(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<DownloadAdminDto>, AppError> {
    assert_permissions(&user, &["admission-downloads.create"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let mut parts = extract_multipart_parts(multipart).await?;
    let input = CreateDownloadInput {
        title: parts.fields.remove("title").unwrap_or_default(),
        description: parts.fields.remove("description"),
        is_active: parts.fields.remove("isActive"),
        file: parts.file,
    };
    Ok(ApiResponse::created(
        use_cases::create::execute(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/admissions/downloads/order",
    tag = "Admission — Downloads",
    request_body = ReorderDownloadsRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<DownloadAdminDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reorder_downloads(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<ReorderDownloadsRequest>,
) -> Result<ApiResponse<Vec<DownloadAdminDto>>, AppError> {
    assert_permissions(&user, &["admission-downloads.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::reorder::execute(&state, actor_id, body).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/downloads/{id}",
    tag = "Admission — Downloads",
    params(("id" = Uuid, Path, description = "Download ID")),
    request_body(content = DownloadMultipartForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<DownloadAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_download(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<DownloadAdminDto>, AppError> {
    assert_permissions(&user, &["admission-downloads.update"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let mut parts = extract_multipart_parts(multipart).await?;
    let input = UpdateDownloadInput {
        title: parts.fields.remove("title"),
        description: parts.fields.remove("description"),
        is_active: parts.fields.remove("isActive"),
        file: parts.file,
    };
    Ok(ApiResponse::ok(
        use_cases::update::execute(&state, actor_id, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/admissions/downloads/{id}",
    tag = "Admission — Downloads",
    params(("id" = Uuid, Path, description = "Download ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 204, description = "Download deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_download(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["admission-downloads.delete"])?;
    let actor_id = user.user_uuid()?;
    use_cases::delete::execute(&state, actor_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
