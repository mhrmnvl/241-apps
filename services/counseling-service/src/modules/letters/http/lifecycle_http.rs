use axum::Json;
use axum::extract::{Multipart, Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::letters::domain::VoidLetterInput;
use crate::modules::letters::http::dto::UploadBinaryFileForm;
use crate::modules::letters::http::multipart::parse_single_file;
use crate::modules::letters::use_cases::{LetterDetailDto, issue, signed_archive, void_letter};
use crate::state::CounselingState;

#[utoipa::path(
    post,
    path = "/counseling-letters/{id}/issue",
    tag = "Counseling Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<LetterDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_issue_letter(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LetterDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.issue"])?;
    let actor_uuid = user.user_uuid()?;
    let issued = issue::execute(&state, &user.user_id, actor_uuid, id).await?;
    Ok(ApiResponse::ok(issued))
}

#[utoipa::path(
    post,
    path = "/counseling-letters/{id}/void",
    tag = "Counseling Letters",
    params(("id" = Uuid, Path)),
    request_body = VoidLetterInput,
    responses(
        (status = 200, body = ApiResponse<LetterDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_letter(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<VoidLetterInput>,
) -> Result<ApiResponse<LetterDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.void"])?;
    let actor_uuid = user.user_uuid()?;
    let voided = void_letter::execute(&state, &user.user_id, actor_uuid, id, input).await?;
    Ok(ApiResponse::ok(voided))
}

#[utoipa::path(
    post,
    path = "/counseling-letters/{id}/signed-archive",
    tag = "Counseling Letters",
    params(("id" = Uuid, Path)),
    request_body(content = UploadBinaryFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<LetterDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_signed_archive(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<LetterDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.update"])?;
    let actor_uuid = user.user_uuid()?;
    let (file_name, bytes) = parse_single_file(multipart).await?;
    let archived =
        signed_archive::execute(&state, &user.user_id, actor_uuid, id, &file_name, bytes).await?;
    Ok(ApiResponse::ok(archived))
}
