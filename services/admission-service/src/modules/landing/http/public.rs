use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::landing::dto::LandingPublishedDto;
use crate::modules::landing::use_cases;
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/landing",
    tag = "Admission — Public",
    security(()),
    responses((status = 200, body = ApiResponse<LandingPublishedDto>))
)]
pub(crate) async fn handle_get_published_landing(
    State(state): State<AdmissionState>,
) -> Result<Response, AppError> {
    let body = ApiResponse::ok(use_cases::get_landing::published(&state).await?);
    Ok((
        [(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=60"),
        )],
        body,
    )
        .into_response())
}

#[utoipa::path(
    get,
    path = "/admissions/landing/images/{id}",
    tag = "Admission — Public",
    params(("id" = Uuid, Path, description = "Landing image ID")),
    security(()),
    responses(
        (status = 200, description = "The landing image bytes with stored MIME type", content_type = "application/octet-stream"),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_stream_landing_image(
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let (image, object) = use_cases::get_image::execute(&state, id).await?;
    let ct = HeaderValue::from_str(&image.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let cl = HeaderValue::from_str(&object.bytes.len().to_string())
        .unwrap_or_else(|_| HeaderValue::from_static("0"));
    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, ct),
            (CONTENT_LENGTH, cl),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            ),
        ],
        Body::from(object.bytes),
    )
        .into_response())
}
