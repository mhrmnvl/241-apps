use axum::extract::{Multipart, Path, State};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::profiles::with_actor_names;
use platform_core::response::ApiResponse;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::outgoing::domain::{OutgoingLetter, SnapshotAssetSlot};
use crate::modules::outgoing::use_cases::{
    download_archive, download_snapshot_asset, upload_archive,
};
use crate::shared::upload::{
    attachment_binary_response, extract_single_file, inline_binary_response,
};
use crate::state::CorrespondenceState;

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UploadOutgoingArchiveForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[utoipa::path(
    post,
    path = "/correspondence/outgoing-letters/{id}/archive-file",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    request_body(content = UploadOutgoingArchiveForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<OutgoingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_outgoing_archive(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.update"])?;
    let (file_name, bytes) = extract_single_file(multipart).await?;
    let updated = upload_archive::execute(&state, &user, id, &file_name, bytes).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    get,
    path = "/correspondence/outgoing-letters/{id}/archive-file",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Outgoing letter archive file bytes", content_type = "application/octet-stream"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_outgoing_archive(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["correspondence-letters.read"])?;
    let (object, original_name) = download_archive::execute(&state, id).await?;
    Ok(attachment_binary_response(object, &original_name))
}

#[utoipa::path(
    get,
    path = "/correspondence/outgoing-letters/{id}/snapshot-asset/{slot}",
    tag = "Correspondence Outgoing Letters",
    params(
        ("id" = Uuid, Path),
        ("slot" = SnapshotAssetSlot, Path)
    ),
    responses(
        (status = 200, description = "Snapshot or live letterhead/signature asset bytes", content_type = "application/octet-stream"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_snapshot_asset(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path((id, raw_slot)): Path<(Uuid, String)>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["correspondence-letters.read"])?;
    let slot = SnapshotAssetSlot::from_path(&raw_slot)?;
    let object = download_snapshot_asset::execute(&state, id, slot).await?;
    Ok(inline_binary_response(object))
}
