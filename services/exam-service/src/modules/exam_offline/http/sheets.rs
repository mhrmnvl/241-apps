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
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::UploadFileForm;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::exam_offline::domain::{OFFLINE_IMPORT_MAX_BYTES, SCORE_SHEET_MIME};
use crate::modules::exam_offline::dto::OfflineImportResultDto;
use crate::modules::exam_offline::use_cases;
use crate::shared::multipart::extract_single_file;
use crate::state::ExamState;

use super::{GRADE_PERMS, READ_PERMS};

#[utoipa::path(
    post,
    path = "/exam-offline/schedules/{id}/import",
    tag = "Exam Offline",
    summary = "Import scores from a filled score sheet (.xlsx or .csv) matched on No. Peserta",
    params(("id" = Uuid, Path)),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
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
) -> Result<ApiResponse<OfflineImportResultDto>, AppError> {
    assert_any_permission(&user, GRADE_PERMS)?;
    let file = extract_single_file(multipart, OFFLINE_IMPORT_MAX_BYTES).await?;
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
) -> Result<Response, AppError> {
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
