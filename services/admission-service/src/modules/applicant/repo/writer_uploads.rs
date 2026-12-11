use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::models::{SaveDocumentDbInput, SavePaymentProofDbInput};
use super::reader_queries::{load_document_by_id, load_payment_by_id};
use crate::modules::applicant::domain::dto_parts::{AdmissionDocumentDto, AdmissionPaymentDto};
use crate::modules::files::{SaveFileRecordInput, save_file_record};
use crate::shared::enums::{AdmissionStatus, is_editable};

async fn lock_status(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<AdmissionStatus, AppError> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    let status_str =
        raw.ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    status_str
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))
}

pub async fn save_document_tx(
    pool: &PgPool,
    input: &SaveDocumentDbInput,
) -> Result<AdmissionDocumentDto, AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_status(&mut tx, input.application_id).await?;
    if !is_editable(status) {
        return Err(AppError::conflict(
            "APPLICATION_NOT_EDITABLE",
            "Berkas hanya bisa diunggah saat formulir masih draf atau diminta revisi",
        ));
    }
    let file = save_file_record(
        &mut *tx,
        &SaveFileRecordInput {
            uploaded_by: Some(input.uploaded_by),
            application_id: Some(input.application_id),
            filename: input.filename.clone(),
            original_name: input.original_name.clone(),
            mime_type: input.mime_type.clone(),
            size_bytes: input.size_bytes,
            storage_key: input.storage_key.clone(),
        },
    )
    .await?;
    let doc_id: Uuid = sqlx::query_scalar(
        "INSERT INTO admission_documents (id, application_id, document_type_id, file_id, status) \
         VALUES ($1, $2, $3, $4, 'PENDING') \
         ON CONFLICT (application_id, document_type_id) DO UPDATE SET \
            file_id = EXCLUDED.file_id, status = 'PENDING', note = NULL, \
            verified_by_id = NULL, verified_at = NULL, updated_at = NOW() \
         RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(input.application_id)
    .bind(input.document_type_id)
    .bind(file.id)
    .fetch_one(&mut *tx)
    .await?;
    let dto = load_document_by_id(&mut *tx, doc_id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub async fn save_attachment_tx(
    pool: &PgPool,
    application_id: Uuid,
    file: &SaveFileRecordInput,
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_status(&mut tx, application_id).await?;
    if !is_editable(status) {
        return Err(AppError::conflict(
            "APPLICATION_NOT_EDITABLE",
            "Lampiran hanya bisa diunggah saat formulir masih draf atau diminta revisi",
        ));
    }
    let saved = save_file_record(&mut *tx, file).await?;
    tx.commit().await?;
    Ok(saved.id)
}

pub async fn save_payment_proof_tx(
    pool: &PgPool,
    input: &SavePaymentProofDbInput,
) -> Result<Option<AdmissionPaymentDto>, AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_status(&mut tx, input.application_id).await?;
    if !matches!(
        status,
        AdmissionStatus::Draft | AdmissionStatus::Submitted | AdmissionStatus::RevisionNeeded
    ) {
        return Err(AppError::conflict(
            "PAYMENT_UPLOAD_FORBIDDEN",
            "Bukti pembayaran hanya bisa diunggah sebelum formulir diverifikasi",
        ));
    }
    let claimed = sqlx::query(
        "UPDATE admission_payments SET \
            bank_name = $2, bank_account_id = $3, sender_account_name = $4, transfer_date = $5, \
            status = 'PENDING', note = NULL, verified_by_id = NULL, verified_at = NULL, updated_at = NOW() \
         WHERE id = $1 AND status <> 'VERIFIED'",
    )
    .bind(input.payment_id)
    .bind(&input.bank_name)
    .bind(input.bank_account_id)
    .bind(&input.sender_account_name)
    .bind(jiff_sqlx::Date::from(input.transfer_date))
    .execute(&mut *tx)
    .await?;
    if claimed.rows_affected() == 0 {
        return Ok(None);
    }
    let file = save_file_record(
        &mut *tx,
        &SaveFileRecordInput {
            uploaded_by: Some(input.uploaded_by),
            application_id: Some(input.application_id),
            filename: input.filename.clone(),
            original_name: input.original_name.clone(),
            mime_type: input.mime_type.clone(),
            size_bytes: input.size_bytes,
            storage_key: input.storage_key.clone(),
        },
    )
    .await?;
    sqlx::query("UPDATE admission_payments SET proof_file_id = $2 WHERE id = $1")
        .bind(input.payment_id)
        .bind(file.id)
        .execute(&mut *tx)
        .await?;
    let dto = load_payment_by_id(&mut *tx, input.payment_id).await?;
    tx.commit().await?;
    Ok(Some(dto))
}
