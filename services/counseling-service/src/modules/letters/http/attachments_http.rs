use axum::Json;
use axum::extract::{Multipart, Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::letters::domain::{LinkEvidenceInput, UpdateLetterAttachmentInput};
use crate::modules::letters::http::dto::UploadLetterAttachmentForm;
use crate::modules::letters::http::multipart::parse_upload_letter_attachment_form;
use crate::modules::letters::use_cases::{LetterAttachmentDto, attachments};
use crate::state::CounselingState;

#[utoipa::path(
    post,
    path = "/counseling-letters/{id}/attachments/link-evidence",
    tag = "Counseling Letter Attachments",
    params(("id" = Uuid, Path)),
    request_body = LinkEvidenceInput,
    responses(
        (status = 201, body = ApiResponse<LetterAttachmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_link_letter_evidence(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<LinkEvidenceInput>,
) -> Result<ApiResponse<LetterAttachmentDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.update"])?;
    let linked = attachments::link_evidence(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::created(linked))
}

#[utoipa::path(
    post,
    path = "/counseling-letters/{id}/attachments/upload",
    tag = "Counseling Letter Attachments",
    params(("id" = Uuid, Path)),
    request_body(content = UploadLetterAttachmentForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<LetterAttachmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_letter_attachment(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<LetterAttachmentDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.update"])?;
    let actor_uuid = user.user_uuid()?;
    let cmd = parse_upload_letter_attachment_form(multipart).await?;
    let uploaded =
        attachments::upload_attachment(&state, &user.user_id, actor_uuid, id, cmd).await?;
    Ok(ApiResponse::created(uploaded))
}

#[utoipa::path(
    patch,
    path = "/counseling-letters/{id}/attachments/{entryId}",
    tag = "Counseling Letter Attachments",
    params(("id" = Uuid, Path), ("entryId" = Uuid, Path)),
    request_body = UpdateLetterAttachmentInput,
    responses(
        (status = 200, body = ApiResponse<LetterAttachmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_letter_attachment(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path((id, entry_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateLetterAttachmentInput>,
) -> Result<ApiResponse<LetterAttachmentDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.update"])?;
    let updated =
        attachments::update_attachment(&state, &user.user_id, id, entry_id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-letters/{id}/attachments/{entryId}",
    tag = "Counseling Letter Attachments",
    params(("id" = Uuid, Path), ("entryId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_letter_attachment(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path((id, entry_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-letters.update"])?;
    attachments::delete_attachment(&state, &user.user_id, id, entry_id).await?;
    Ok(ApiResponse::ok(true))
}
