use axum::extract::multipart::{Field, MultipartError, MultipartRejection};
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::cash_transactions::dto::{CashTransactionDto, UploadProofForm};
use crate::modules::cash_transactions::use_cases;
use crate::shared::http_headers::attachment_response;
use crate::shared::proof_upload::ProofUploadError;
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
    request_body(content = UploadProofForm, content_type = "multipart/form-data"),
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
) -> Result<ApiResponse<CashTransactionDto>, ProofUploadError> {
    assert_permissions(&user, &["finance-transactions.create"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_rejection(&err))?;
    let (file_name, bytes) = extract_proof_file(multipart).await?;
    let updated = use_cases::upload_proof::execute(&state, id, actor_id, &file_name, bytes).await?;
    Ok(ApiResponse::ok(updated))
}

fn map_rejection(err: &MultipartRejection) -> ProofUploadError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ProofUploadError::PayloadTooLarge("Ukuran berkas bukti maksimal 5 MB".to_owned());
    }
    ProofUploadError::App(AppError::bad_request_code(
        "INVALID_PROOF_FILE",
        format!("Data multipart tidak valid: {err}"),
    ))
}

fn map_multipart_err(err: &MultipartError) -> ProofUploadError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE || is_length_limit_error(err) {
        return ProofUploadError::PayloadTooLarge("Ukuran berkas bukti maksimal 5 MB".to_owned());
    }
    ProofUploadError::App(AppError::bad_request_code(
        "INVALID_PROOF_FILE",
        format!("Gagal membaca data multipart: {err}"),
    ))
}

fn is_length_limit_error(err: &dyn std::error::Error) -> bool {
    let mut current: Option<&dyn std::error::Error> = Some(err);
    while let Some(source) = current {
        if source
            .to_string()
            .to_ascii_lowercase()
            .contains("length limit")
        {
            return true;
        }
        current = source.source();
    }
    false
}

async fn read_file_field(field: Field<'_>) -> Result<(String, Vec<u8>), ProofUploadError> {
    let file_name = field
        .file_name()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("proof")
        .to_owned();
    let bytes = field
        .bytes()
        .await
        .map_err(|err| map_multipart_err(&err))?
        .to_vec();
    Ok((file_name, bytes))
}

async fn extract_proof_file(
    mut multipart: Multipart,
) -> Result<(String, Vec<u8>), ProofUploadError> {
    let mut file_data: Option<(String, Vec<u8>)> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        if field.name() == Some("file") {
            if file_data.is_some() {
                return Err(ProofUploadError::App(AppError::bad_request_code(
                    "INVALID_PROOF_FILE",
                    "Hanya satu berkas bukti yang diizinkan",
                )));
            }
            file_data = Some(read_file_field(field).await?);
        }
    }
    file_data.ok_or_else(|| {
        ProofUploadError::App(AppError::bad_request_code(
            "INVALID_PROOF_FILE",
            "Berkas bukti wajib dilampirkan",
        ))
    })
}
