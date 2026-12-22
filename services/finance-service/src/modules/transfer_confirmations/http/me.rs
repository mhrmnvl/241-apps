use crate::shared::proof_upload::rejection_error;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, Query, State};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::me_multipart::extract_confirmation_multipart;
use crate::modules::transfer_confirmations::dto::{
    CreateMeTransferConfirmationForm, ListMeTransferConfirmationsQuery,
    ListTransferConfirmationsQuery, MeBankAccountDto, TransferConfirmationDto,
};
use crate::modules::transfer_confirmations::use_cases;
use crate::shared::http_headers::attachment_response;
use crate::shared::proof_upload::ProofUploadError;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/me/finance/bank-accounts",
    tag = "My Finance (Student Self-Service)",
    responses(
        (status = 200, body = ApiResponse<Vec<MeBankAccountDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_bank_accounts(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
) -> Result<ApiResponse<Vec<MeBankAccountDto>>, AppError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let accounts = use_cases::list_bank_accounts::execute(&state).await?;
    Ok(ApiResponse::ok(accounts))
}

#[utoipa::path(
    get,
    path = "/me/finance/transfer-confirmations",
    tag = "My Finance (Student Self-Service)",
    params(ListMeTransferConfirmationsQuery),
    responses(
        (status = 200, body = PaginatedResponse<TransferConfirmationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_me_transfer_confirmations(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListMeTransferConfirmationsQuery>,
) -> Result<PaginatedResponse<TransferConfirmationDto>, AppError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let user_id = user.user_uuid()?;
    use_cases::list::execute(
        &state,
        ListTransferConfirmationsQuery {
            page: query.page,
            limit: query.limit,
            status: query.status,
            payer_user_id: Some(user_id),
            ..ListTransferConfirmationsQuery::default()
        },
    )
    .await
}

#[utoipa::path(
    post,
    path = "/me/finance/transfer-confirmations",
    tag = "My Finance (Student Self-Service)",
    request_body(content = CreateMeTransferConfirmationForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<TransferConfirmationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_me_transfer_confirmation(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<TransferConfirmationDto>, ProofUploadError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let payer_user_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| rejection_error(&err))?;
    let input = extract_confirmation_multipart(payer_user_id, multipart).await?;
    let created = use_cases::create_me::execute(&state, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    get,
    path = "/me/finance/transfer-confirmations/{id}/proof",
    tag = "My Finance (Student Self-Service)",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Proof file bytes", content_type = "application/octet-stream"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_me_transfer_confirmation_proof(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["finance-bills.read-own"])?;
    let user_id = user.user_uuid()?;
    let (proof, obj) = use_cases::download_proof::execute(&state, id, Some(user_id)).await?;
    Ok(attachment_response(
        obj.bytes,
        &proof.mime_type,
        &proof.original_name,
    ))
}
