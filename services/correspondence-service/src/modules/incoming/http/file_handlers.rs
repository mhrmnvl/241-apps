use axum::extract::{Multipart, Path, State};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::profiles::with_actor_names;
use platform_core::response::ApiResponse;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::incoming::domain::IncomingLetter;
use crate::modules::incoming::use_cases::{download_file, upload_file};
use crate::shared::upload::{attachment_binary_response, extract_single_file};
use crate::state::CorrespondenceState;

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UploadIncomingFileForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[utoipa::path(
    post,
    path = "/correspondence/incoming-letters/{id}/file",
    tag = "Correspondence Incoming Letters",
    params(("id" = Uuid, Path)),
    request_body(content = UploadIncomingFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<IncomingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_incoming_file(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<IncomingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-incoming.update"])?;
    let (file_name, bytes) = extract_single_file(multipart).await?;
    let updated = upload_file::execute(&state, &user, id, &file_name, bytes).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    get,
    path = "/correspondence/incoming-letters/{id}/file",
    tag = "Correspondence Incoming Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Incoming letter scan file bytes", content_type = "application/octet-stream"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_incoming_file(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["correspondence-incoming.read"])?;
    let (object, original_name) = download_file::execute(&state, id).await?;
    Ok(attachment_binary_response(object, &original_name))
}
