use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::UploadFileForm;
use platform_core::multipart::read_single_file;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::cash_transactions::dto::CashTransactionDto;
use crate::modules::cash_transactions::use_cases;
use crate::shared::http_headers::attachment_response;
use crate::shared::proof_upload::upload_error;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-transactions/{id}/proof",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Proof file bytes", content_type = "application/octet-stream"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_cash_transaction_proof(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["finance-transactions.read"])?;
    let (proof, obj) = use_cases::download_proof::execute(&state, id).await?;
    Ok(attachment_response(
        obj.bytes,
        &proof.mime_type,
        &proof.original_name,
    ))
}

#[utoipa::path(
    put,
    path = "/finance-transactions/{id}/proof",
    tag = "Finance Cash Transactions",
    params(("id" = Uuid, Path)),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<CashTransactionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_cash_transaction_proof(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<CashTransactionDto>, AppError> {
    assert_permissions(&user, &["finance-transactions.create"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(upload_error)?;
    let file = read_single_file(multipart, "file", "proof")
        .await
        .map_err(upload_error)?;
    let updated =
        use_cases::upload_proof::execute(&state, id, actor_id, &file.name, file.bytes).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}
