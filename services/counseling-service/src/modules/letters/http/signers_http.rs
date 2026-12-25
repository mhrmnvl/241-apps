use axum::Json;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::UploadFileForm;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::letters::domain::{CreateSignerInput, UpdateSignerInput};
use crate::modules::letters::http::dto::ListSignersQuery;
use crate::modules::letters::http::multipart::parse_single_file;
use crate::modules::letters::use_cases::LetterSignerDto;
use crate::modules::letters::use_cases::signers;
use crate::state::CounselingState;

#[utoipa::path(
    get,
    path = "/counseling-signers",
    tag = "Counseling Signers",
    params(ListSignersQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LetterSignerDto>>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_signers(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<ListSignersQuery>,
) -> Result<ApiResponse<Vec<LetterSignerDto>>, AppError> {
    assert_permissions(&user, &["counseling-letters.read"])?;
    Ok(ApiResponse::ok(
        signers::list_signers(&state, query.is_active).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/counseling-signers",
    tag = "Counseling Signers",
    request_body = CreateSignerInput,
    responses(
        (status = 201, body = ApiResponse<LetterSignerDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_signer(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<CreateSignerInput>,
) -> Result<ApiResponse<LetterSignerDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    let created = signers::create_signer(&state, &user.user_id, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/counseling-signers/{id}",
    tag = "Counseling Signers",
    params(("id" = Uuid, Path)),
    request_body = UpdateSignerInput,
    responses(
        (status = 200, body = ApiResponse<LetterSignerDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_signer(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSignerInput>,
) -> Result<ApiResponse<LetterSignerDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    let updated = signers::update_signer(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-signers/{id}",
    tag = "Counseling Signers",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_signer(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    signers::delete_signer(&state, &user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/counseling-signers/{id}/signature",
    tag = "Counseling Signers",
    params(("id" = Uuid, Path)),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<LetterSignerDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_signer_signature(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<LetterSignerDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    let actor_uuid = user.user_uuid()?;
    let (file_name, bytes) = parse_single_file(multipart).await?;
    let updated =
        signers::upload_signature(&state, &user.user_id, actor_uuid, id, &file_name, bytes).await?;
    Ok(ApiResponse::ok(updated))
}
