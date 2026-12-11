use axum::body::Body;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::{OFFLINE_IMPORT_MAX_BYTES, SCORE_SHEET_MIME};
use crate::modules::exam_offline::dtos::{OfflineImportForm, OfflineImportResultDto};
use crate::modules::exam_offline::use_cases;
use crate::shared::multipart::extract_single_file;
use crate::state::ExamState;

use super::{GRADE_PERMS, READ_PERMS};

const FILE_TOO_LARGE_MSG: &str = "Ukuran berkas maksimal 1 MB";
const FILE_REQUIRED_MSG: &str = "Berkas wajib dilampirkan";

fn map_multipart_rejection(err: &MultipartRejection) -> ExamError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ExamError::payload_too_large(FILE_TOO_LARGE_MSG);
    }
    ExamError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Data multipart tidak valid: {err}"),
    )
}

#[utoipa::path(
    post,
    path = "/exam-offline/schedules/{id}/import",
    tag = "Exam Offline",
    summary = "Import scores from a filled score sheet (.xlsx or .csv) matched on No. Peserta",
    params(("id" = Uuid, Path)),
    request_body(content = OfflineImportForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<OfflineImportResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_import_scores(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<OfflineImportResultDto>, ExamError> {
    assert_any_permission(&user, GRADE_PERMS)?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let file = extract_single_file(
        multipart,
        OFFLINE_IMPORT_MAX_BYTES,
        FILE_TOO_LARGE_MSG,
        FILE_REQUIRED_MSG,
    )
    .await?;
    let result =
        use_cases::import_scores::import_offline_scores(&state, &user, id, file, Timestamp::now())
            .await?;
    Ok(ApiResponse::ok(result.into()))
}

#[utoipa::path(
    get,
    path = "/exam-offline/schedules/{id}/sheet",
    tag = "Exam Offline",
    summary = "Download the prefilled score sheet (.xlsx)",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "The score sheet", content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_sheet(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<Response, ExamError> {
    assert_any_permission(&user, READ_PERMS)?;
    let sheet = use_cases::build_sheet::build_score_sheet(&state, &user, id).await?;
    let disposition =
        HeaderValue::from_str(&format!("attachment; filename=\"{}\"", sheet.filename))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment"));
    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static(SCORE_SHEET_MIME)),
            (CONTENT_LENGTH, HeaderValue::from(sheet.bytes.len())),
            (CONTENT_DISPOSITION, disposition),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        Body::from(sheet.bytes),
    )
        .into_response())
}
