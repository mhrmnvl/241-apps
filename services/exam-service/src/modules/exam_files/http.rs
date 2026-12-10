use axum::Router;
use axum::body::Body;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_files::domain::{ExamFileDto, ExamFileUploadForm};
use crate::modules::exam_files::use_cases;
use crate::shared::multipart::extract_single_file;
use crate::shared::upload_magic::EXAM_IMAGE_MAX_BYTES;
use crate::state::ExamState;

const IMAGE_TOO_LARGE_MSG: &str = "Ukuran gambar maksimal 2 MB";
const IMAGE_REQUIRED_MSG: &str = "Gambar wajib dilampirkan";

#[derive(OpenApi)]
#[openapi(
    paths(handle_upload_exam_file, handle_download_exam_file),
    components(schemas(ExamFileDto, ExamFileUploadForm))
)]
pub struct ExamFilesApi;

pub fn router() -> Router<ExamState> {
    Router::new().route("/exam-files/{id}", get(handle_download_exam_file))
}

pub fn upload_router() -> Router<ExamState> {
    Router::new().route("/exam-files", post(handle_upload_exam_file))
}

fn map_rejection(err: &MultipartRejection) -> ExamError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ExamError::payload_too_large(IMAGE_TOO_LARGE_MSG);
    }
    ExamError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Data multipart tidak valid: {err}"),
    )
}

#[utoipa::path(
    post,
    path = "/exam-files",
    tag = "Exam Files",
    summary = "Upload a question image (JPG, PNG or WebP, 2 MB)",
    request_body(content = ExamFileUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<ExamFileDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_exam_file(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<ExamFileDto>, ExamError> {
    assert_permissions(&user, &["exam-questions.create"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_rejection(&err))?;
    let file = extract_single_file(
        multipart,
        EXAM_IMAGE_MAX_BYTES,
        IMAGE_TOO_LARGE_MSG,
        IMAGE_REQUIRED_MSG,
    )
    .await?;
    let record =
        use_cases::upload_exam_image(&state, file.bytes, &file.file_name, actor_id).await?;
    Ok(ApiResponse::created(ExamFileDto::from(record)))
}

#[utoipa::path(
    get,
    path = "/exam-files/{id}",
    tag = "Exam Files",
    summary = "Stream a question image",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "The image bytes", content_type = "image/png"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_exam_file(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<Response, ExamError> {
    assert_permissions(&user, &["exam-questions.read"])?;
    let (record, stored) = use_cases::read_exam_file(&state, id).await?;
    let content_type = HeaderValue::from_str(&record.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let content_length = HeaderValue::from(stored.bytes.len());
    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, content_type),
            (CONTENT_LENGTH, content_length),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (
                CACHE_CONTROL,
                HeaderValue::from_static("private, max-age=86400"),
            ),
        ],
        Body::from(stored.bytes),
    )
        .into_response())
}
