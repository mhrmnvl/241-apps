use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::downloads::dto::ActiveDownloadDto;
use crate::modules::downloads::use_cases;
use crate::shared::http_utils::content_disposition;
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/downloads/active",
    tag = "Admission — Public",
    security(()),
    responses((status = 200, body = ApiResponse<Vec<ActiveDownloadDto>>))
)]
pub(crate) async fn handle_list_active_downloads(
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<Vec<ActiveDownloadDto>>, AppError> {
    Ok(ApiResponse::ok(use_cases::list::active(&state).await?))
}

#[utoipa::path(
    get,
    path = "/admissions/downloads/{id}/file",
    tag = "Admission — Public",
    params(("id" = Uuid, Path, description = "Download ID")),
    security(()),
    responses(
        (status = 200, description = "The PDF bytes as an attachment", content_type = "application/pdf"),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_stream_download_file(
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let (download, object) = use_cases::get_file::execute(&state, id).await?;
    let cl = HeaderValue::from_str(&object.bytes.len().to_string())
        .unwrap_or_else(|_| HeaderValue::from_static("0"));
    let disp = HeaderValue::from_str(&content_disposition("attachment", &download.file_name))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"));
    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static("application/pdf")),
            (CONTENT_LENGTH, cl),
            (CONTENT_DISPOSITION, disp),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=300"),
            ),
        ],
        Body::from(object.bytes),
    )
        .into_response())
}
