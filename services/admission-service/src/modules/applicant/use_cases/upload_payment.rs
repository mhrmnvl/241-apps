use platform_core::error::AppError;
use uuid::Uuid;

use super::best_effort_delete_s3;
use crate::modules::applicant::domain::dto::UploadPaymentProofInput;
use crate::modules::applicant::domain::dto_parts::AdmissionPaymentDto;
use crate::modules::applicant::domain::validation::validate_payment_fields;
use crate::modules::applicant::repo::models::{ApplicationPaymentRef, SavePaymentProofDbInput};
use crate::modules::applicant::repo::reader_refs::{
    find_application_payment_by_id, find_application_payment_by_user,
};
use crate::modules::applicant::repo::writer_uploads::save_payment_proof_tx;
use crate::modules::bank_accounts::find_active_bank_account;
use crate::modules::waves::is_wave_full_by_id;
use crate::shared::enums::{AdmissionPaymentStatus, AdmissionStatus};
use crate::shared::time::admission_today;
use crate::shared::upload::validate_admission_document;
use crate::state::AdmissionState;

async fn assert_payment_upload_eligible(
    state: &AdmissionState,
    app: &ApplicationPaymentRef,
    bank_account_id: Uuid,
) -> Result<(), AppError> {
    if !matches!(
        app.status,
        AdmissionStatus::Draft | AdmissionStatus::Submitted | AdmissionStatus::RevisionNeeded
    ) {
        return Err(AppError::conflict(
            "PAYMENT_UPLOAD_FORBIDDEN",
            "Bukti pembayaran hanya bisa diunggah sebelum formulir diverifikasi",
        ));
    }
    if app.payment_status == AdmissionPaymentStatus::Verified {
        return Err(AppError::conflict(
            "PAYMENT_ALREADY_VERIFIED",
            "Pembayaran sudah diverifikasi",
        ));
    }
    if is_wave_full_by_id(&state.pool, app.wave_id).await? {
        return Err(AppError::conflict("WAVE_FULL", "Gelombang penuh"));
    }
    if find_active_bank_account(&state.pool, bank_account_id)
        .await?
        .is_none()
    {
        return Err(AppError::bad_request("Rekening tujuan tidak tersedia"));
    }
    Ok(())
}

async fn upload_for_payment(
    state: &AdmissionState,
    app: ApplicationPaymentRef,
    mut input: UploadPaymentProofInput,
) -> Result<AdmissionPaymentDto, AppError> {
    let (raw_name, raw_bytes) = input
        .file
        .take()
        .ok_or_else(|| AppError::bad_request_code("EMPTY_FILE", "Berkas unggahan wajib diisi"))?;
    let uploaded = validate_admission_document(&raw_name, raw_bytes)?;
    let size_bytes = i32::try_from(uploaded.size_bytes)
        .map_err(|_| AppError::bad_request("Ukuran berkas melebihi batas"))?;
    let (bank_name, sender_account_name, transfer_date) =
        validate_payment_fields(&input, admission_today(&state.tz))?;

    assert_payment_upload_eligible(state, &app, input.bank_account_id).await?;

    let filename = format!("{}.{}", Uuid::new_v4(), uploaded.extension);
    let storage_key = format!("admission/payments/{filename}");
    state
        .storage
        .put(&storage_key, uploaded.bytes, uploaded.mime_type)
        .await?;

    let db_input = SavePaymentProofDbInput {
        application_id: app.application_id,
        payment_id: app.payment_id,
        uploaded_by: input.uploaded_by,
        bank_name,
        bank_account_id: input.bank_account_id,
        sender_account_name,
        transfer_date,
        filename,
        original_name: uploaded.original_name,
        mime_type: uploaded.mime_type.to_owned(),
        size_bytes,
        storage_key: storage_key.clone(),
    };
    match save_payment_proof_tx(&state.pool, &db_input).await {
        Ok(Some(dto)) => Ok(dto),
        Ok(None) => {
            best_effort_delete_s3(state, &storage_key).await;
            Err(AppError::conflict(
                "PAYMENT_ALREADY_VERIFIED",
                "Pembayaran sudah diverifikasi",
            ))
        }
        Err(err) => {
            best_effort_delete_s3(state, &storage_key).await;
            Err(err)
        }
    }
}

pub async fn upload_my_payment_proof(
    state: &AdmissionState,
    user_id: Uuid,
    input: UploadPaymentProofInput,
) -> Result<AdmissionPaymentDto, AppError> {
    let app = find_application_payment_by_user(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    upload_for_payment(state, app, input).await
}

pub async fn upload_payment_proof_for_application(
    state: &AdmissionState,
    input: UploadPaymentProofInput,
) -> Result<AdmissionPaymentDto, AppError> {
    let app = find_application_payment_by_id(&state.pool, input.application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    upload_for_payment(state, app, input).await
}
