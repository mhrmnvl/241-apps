use axum::extract::{Multipart, Path, State};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::UploadFileForm;
use platform_core::multipart::{MultipartFailure, read_single_file};
use platform_core::response::ApiResponse;
use platform_core::storage::upload_guard::invalid_file_type;
use uuid::Uuid;

use super::super::domain::MAX_PACKAGE_BYTES;
use super::super::dto::PersisClassStatusDto;
use super::super::use_cases;
use super::PERMISSION;
use crate::shared::attachment::attachment;
use crate::state::AssessmentState;

const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const ZIP_MIME: &str = "application/zip";

#[utoipa::path(
    get,
    path = "/persis-reports/classrooms/{classroomId}/roster",
    tag = "PERSIS Report",
    params(("classroomId" = Uuid, Path)),
    responses(
        (status = 200, description = "Class list in the PERSIS layout", content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_persis_roster(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, PERMISSION)?;
    let file = use_cases::download_roster(&state, classroom_id).await?;
    attachment(file.bytes, XLSX_MIME, &file.file_name)
}

#[utoipa::path(
    post,
    path = "/persis-reports/classrooms/{classroomId}/package",
    tag = "PERSIS Report",
    params(("classroomId" = Uuid, Path)),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<PersisClassStatusDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_persis_upload(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<PersisClassStatusDto>, AppError> {
    assert_permissions(&user, PERMISSION)?;
    let upload_error = |failure: MultipartFailure| failure.into_error(MAX_PACKAGE_BYTES);
    let file = read_single_file(multipart, "file", "")
        .await
        .map_err(upload_error)?;
    if file.bytes.len() > MAX_PACKAGE_BYTES {
        return Err(upload_error(MultipartFailure::TooLarge));
    }
    if !file.name.to_ascii_lowercase().ends_with(".zip") {
        return Err(invalid_file_type(&["ZIP"]));
    }
    Ok(ApiResponse::ok(
        use_cases::upload_package(&state, &user, classroom_id, file.bytes).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/persis-reports/classrooms/{classroomId}/status",
    tag = "PERSIS Report",
    params(("classroomId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PersisClassStatusDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_persis_status(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
) -> Result<ApiResponse<PersisClassStatusDto>, AppError> {
    assert_permissions(&user, PERMISSION)?;
    Ok(ApiResponse::ok(
        use_cases::get_status(&state, classroom_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/persis-reports/classrooms/{classroomId}/filled",
    tag = "PERSIS Report",
    params(("classroomId" = Uuid, Path)),
    responses(
        (status = 200, description = "The package filled from the app", content_type = "application/zip"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_persis_filled(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, PERMISSION)?;
    let file = use_cases::download_filled(&state, classroom_id).await?;
    attachment(file.bytes, ZIP_MIME, &file.file_name)
}
