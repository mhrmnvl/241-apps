use axum::extract::{Multipart, Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::signers::domain::{CorrespondenceSigner, CreateSignerInput, UpdateSignerInput};
use crate::modules::signers::use_cases::{
    create_signer, delete_signer, download_signature, list_signers, update_signer, upload_signature,
};
use crate::shared::upload::{extract_single_file, inline_binary_response};
use crate::state::CorrespondenceState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListSignersQuery {
    pub include_inactive: Option<bool>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UploadSignerSignatureForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/signers",
            get(handle_list_signers).post(handle_create_signer),
        )
        .route(
            "/correspondence/signers/{id}",
            patch(handle_update_signer).delete(handle_delete_signer),
        )
        .route(
            "/correspondence/signers/{id}/signature",
            get(handle_download_signer_signature),
        )
}

pub(crate) fn upload_router() -> Router<CorrespondenceState> {
    Router::new().route(
        "/correspondence/signers/{id}/signature",
        post(handle_upload_signer_signature),
    )
}

#[utoipa::path(
    get,
    path = "/correspondence/signers",
    tag = "Correspondence Signers",
    params(ListSignersQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<CorrespondenceSigner>>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_signers(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<ListSignersQuery>,
) -> Result<ApiResponse<Vec<CorrespondenceSigner>>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-settings.read",
            "correspondence-letters.read",
        ],
    )?;
    let signers = list_signers::execute(&state, query.include_inactive.unwrap_or(false)).await?;
    Ok(ApiResponse::ok(signers))
}

#[utoipa::path(
    post,
    path = "/correspondence/signers",
    tag = "Correspondence Signers",
    request_body = CreateSignerInput,
    responses(
        (status = 201, body = ApiResponse<CorrespondenceSigner>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_signer(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Json(input): Json<CreateSignerInput>,
) -> Result<ApiResponse<CorrespondenceSigner>, AppError> {
    assert_permissions(&user, &["correspondence-settings.manage"])?;
    let created = create_signer::execute(&state, &user.user_id, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/correspondence/signers/{id}",
    tag = "Correspondence Signers",
    params(("id" = Uuid, Path)),
    request_body = UpdateSignerInput,
    responses(
        (status = 200, body = ApiResponse<CorrespondenceSigner>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_signer(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSignerInput>,
) -> Result<ApiResponse<CorrespondenceSigner>, AppError> {
    assert_permissions(&user, &["correspondence-settings.manage"])?;
    let updated = update_signer::execute(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/correspondence/signers/{id}",
    tag = "Correspondence Signers",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Penandatangan berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_signer(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["correspondence-settings.manage"])?;
    delete_signer::execute(&state, &user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/correspondence/signers/{id}/signature",
    tag = "Correspondence Signers",
    params(("id" = Uuid, Path)),
    request_body(content = UploadSignerSignatureForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<CorrespondenceSigner>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_signer_signature(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<CorrespondenceSigner>, AppError> {
    assert_permissions(&user, &["correspondence-settings.manage"])?;
    let (file_name, bytes) = extract_single_file(multipart).await?;
    let updated = upload_signature::execute(&state, &user.user_id, id, &file_name, bytes).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    get,
    path = "/correspondence/signers/{id}/signature",
    tag = "Correspondence Signers",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Signature image bytes", content_type = "application/octet-stream"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_signer_signature(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-settings.read",
            "correspondence-letters.read",
        ],
    )?;
    let object = download_signature::execute(&state, id).await?;
    Ok(inline_binary_response(object))
}
