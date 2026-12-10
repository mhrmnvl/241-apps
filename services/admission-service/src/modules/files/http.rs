use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use serde::Deserialize;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use super::use_cases;
use crate::shared::http_utils::content_disposition;
use crate::state::AdmissionState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetFileQuery {
    pub download: Option<String>,
}

#[derive(OpenApi)]
#[openapi(paths(handle_stream_file), components(schemas()))]
pub(crate) struct FilesApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new().route("/admissions/files/{fileId}", get(handle_stream_file))
}

#[utoipa::path(
    get,
    path = "/admissions/files/{fileId}",
    tag = "Admission — Files",
    params(
        ("fileId" = Uuid, Path, description = "File ID"),
        GetFileQuery
    ),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, description = "The file bytes with their stored content type", content_type = "application/octet-stream"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_stream_file(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(file_id): Path<Uuid>,
    Query(query): Query<GetFileQuery>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["admissions.read"])?;
    let (file, object) = use_cases::get_admission_file(&state, file_id).await?;
    let disp_type = if query.download.as_deref() == Some("1") {
        "attachment"
    } else {
        "inline"
    };
    let ct = HeaderValue::from_str(&file.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let cl = HeaderValue::from_str(&object.bytes.len().to_string())
        .unwrap_or_else(|_| HeaderValue::from_static("0"));
    let disp = HeaderValue::from_str(&content_disposition(disp_type, &file.original_name))
        .unwrap_or_else(|_| HeaderValue::from_static("inline"));
    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, ct),
            (CONTENT_LENGTH, cl),
            (CONTENT_DISPOSITION, disp),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(object.bytes),
    )
        .into_response())
}
