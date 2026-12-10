use axum::extract::Multipart;
use axum::extract::multipart::{Field, MultipartError, MultipartRejection};
use axum::http::StatusCode;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::transfer_confirmations::domain::TransferConfirmationItemInput;
use crate::modules::transfer_confirmations::dto::TransferConfirmationItemInputDto;
use crate::modules::transfer_confirmations::use_cases::create_me::CreateMeConfirmationInput;
use crate::shared::date::parse_accounting_date;
use crate::shared::proof_upload::ProofUploadError;

#[derive(Default)]
struct RawConfirmationParts {
    target_cash_account_id: Option<String>,
    transfer_date: Option<String>,
    items_json: Option<String>,
    note: Option<String>,
    file: Option<(String, Vec<u8>)>,
}

pub(super) async fn extract_confirmation_multipart(
    payer_user_id: Uuid,
    mut multipart: Multipart,
) -> Result<CreateMeConfirmationInput, ProofUploadError> {
    let mut parts = RawConfirmationParts::default();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        consume_field(&mut parts, field).await?;
    }
    build_input(payer_user_id, parts)
}

async fn consume_field(
    parts: &mut RawConfirmationParts,
    field: Field<'_>,
) -> Result<(), ProofUploadError> {
    let Some(name) = field.name().map(str::to_owned) else {
        return Ok(());
    };
    match name.as_str() {
        "targetCashAccountId" => {
            parts.target_cash_account_id = Some(read_text_field(field).await?);
        }
        "transferDate" => {
            parts.transfer_date = Some(read_text_field(field).await?);
        }
        "items" => {
            parts.items_json = Some(read_text_field(field).await?);
        }
        "note" => {
            parts.note = Some(read_text_field(field).await?);
        }
        "file" => {
            if parts.file.is_some() {
                return Err(ProofUploadError::App(AppError::bad_request_code(
                    "INVALID_PROOF_FILE",
                    "Hanya satu berkas bukti yang diizinkan",
                )));
            }
            parts.file = Some(read_file_field(field).await?);
        }
        _ => {}
    }
    Ok(())
}

fn build_input(
    payer_user_id: Uuid,
    parts: RawConfirmationParts,
) -> Result<CreateMeConfirmationInput, ProofUploadError> {
    let raw_account = parts
        .target_cash_account_id
        .ok_or_else(|| AppError::bad_request("targetCashAccountId wajib diisi"))?;
    let target_cash_account_id: Uuid = raw_account
        .trim()
        .parse()
        .map_err(|_| AppError::bad_request("targetCashAccountId harus berupa UUID yang valid"))?;

    let raw_date = parts
        .transfer_date
        .ok_or_else(|| AppError::bad_request("transferDate wajib diisi"))?;
    let transfer_date = parse_accounting_date(&raw_date)?;

    let raw_items = parts
        .items_json
        .ok_or_else(|| AppError::bad_request("items wajib diisi"))?;
    let parsed_items: Vec<TransferConfirmationItemInputDto> = serde_json::from_str(&raw_items)
        .map_err(|err| AppError::bad_request(format!("Format JSON items tidak valid: {err}")))?;
    let items = parsed_items
        .into_iter()
        .map(|item| TransferConfirmationItemInput {
            bill_id: item.bill_id,
            bill_item_id: item.bill_item_id,
            amount: item.amount,
        })
        .collect();

    let (file_name, file_bytes) = parts.file.ok_or_else(|| {
        ProofUploadError::App(AppError::bad_request_code(
            "INVALID_PROOF_FILE",
            "Berkas bukti wajib dilampirkan",
        ))
    })?;

    Ok(CreateMeConfirmationInput {
        payer_user_id,
        target_cash_account_id,
        transfer_date,
        items,
        note: parts.note,
        file_name,
        file_bytes,
    })
}

async fn read_text_field(field: Field<'_>) -> Result<String, ProofUploadError> {
    field.text().await.map_err(|err| map_multipart_err(&err))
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

pub(super) fn map_rejection(err: &MultipartRejection) -> ProofUploadError {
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
