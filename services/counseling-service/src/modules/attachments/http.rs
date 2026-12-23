use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::attachments::use_cases::load_authorized_content;
use crate::state::CounselingState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttachmentContentQuery {
    pub download: Option<bool>,
}

pub(crate) fn router() -> Router<CounselingState> {
    Router::new().route(
        "/counseling-attachments/{id}/content",
        get(handle_get_attachment_content),
    )
}

fn is_inline_mime(mime_type: &str) -> bool {
    matches!(
        mime_type,
        "image/jpeg" | "image/png" | "image/webp" | "application/pdf"
    )
}

fn sanitize_header_filename(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = clean.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        "attachment".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[utoipa::path(
    get,
    path = "/counseling-attachments/{id}/content",
    tag = "Counseling Attachments",
    params(
        ("id" = Uuid, Path),
        AttachmentContentQuery
    ),
    responses(
        (status = 200, description = "Attachment file bytes", content_type = "application/octet-stream"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_attachment_content(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Query(query): Query<AttachmentContentQuery>,
) -> Result<Response, AppError> {
    let content = load_authorized_content(&state, &user, id).await?;
    let download = query.download.unwrap_or(false);
    let disposition_kind = if !download && is_inline_mime(&content.mime_type) {
        "inline"
    } else {
        "attachment"
    };
    let safe_name = sanitize_header_filename(&content.original_name);
    let content_type = HeaderValue::from_str(&content.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let disposition =
        HeaderValue::from_str(&format!("{disposition_kind}; filename=\"{safe_name}\""))
            .map_err(|_| AppError::internal("invalid attachment disposition header"))?;

    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, content_type),
            (CONTENT_DISPOSITION, disposition),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
        ],
        Body::from(content.bytes),
    )
        .into_response())
}
