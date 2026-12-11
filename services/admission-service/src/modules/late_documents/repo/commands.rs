use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::SaveLateDocumentDbInput;
use crate::modules::files::{SaveFileRecordInput, save_file_record};
use crate::modules::late_documents::domain::dto::LateDocumentSavedDto;
use crate::modules::late_documents::domain::policy::TRACKED_STATUSES;
use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionStatus,
};

async fn check_late_document_type(
    tx: &mut Transaction<'_, Postgres>,
    document_type_id: Uuid,
) -> Result<(), AppError> {
    let doc_type: Option<(bool, String)> = sqlx::query_as(
        "SELECT is_active, requirement FROM admission_document_types WHERE id = $1 FOR SHARE",
    )
    .bind(document_type_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some((is_active, req_raw)) = doc_type else {
        return Err(AppError::not_found("Berkas susulan tidak ditemukan"));
    };
    let req = req_raw
        .parse::<AdmissionDocumentRequirement>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if !is_active || req != AdmissionDocumentRequirement::Later {
        return Err(AppError::conflict(
            "NOT_LATE_DOCUMENT",
            "Jenis berkas ini tidak lagi aktif sebagai berkas susulan",
        ));
    }
    Ok(())
}

async fn check_upload_preconditions(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    document_type_id: Uuid,
) -> Result<(), AppError> {
    let app_status_raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(status_raw) = app_status_raw else {
        return Err(AppError::not_found("Berkas susulan tidak ditemukan"));
    };
    let app_status = status_raw
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if !TRACKED_STATUSES.contains(&app_status) {
        return Err(AppError::conflict(
            "LATE_DOCUMENT_NOT_TRACKED",
            "Pendaftaran ini belum bisa menerima berkas susulan",
        ));
    }
    check_late_document_type(tx, document_type_id).await?;
    let existing_status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_documents \
         WHERE application_id = $1 AND document_type_id = $2 FOR UPDATE",
    )
    .bind(application_id)
    .bind(document_type_id)
    .fetch_optional(&mut **tx)
    .await?;
    if existing_status.as_deref() == Some(AdmissionDocumentStatus::Approved.as_str()) {
        return Err(AppError::conflict(
            "LATE_DOCUMENT_APPROVED",
            "Berkas sudah disetujui, tolak dulu bila perlu diganti",
        ));
    }
    Ok(())
}

pub(in crate::modules::late_documents) async fn save_late_document_tx(
    pool: &PgPool,
    input: &SaveLateDocumentDbInput,
) -> Result<LateDocumentSavedDto, AppError> {
    let mut tx = pool.begin().await?;
    check_upload_preconditions(&mut tx, input.application_id, input.document_type_id).await?;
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
    tx.commit().await?;
    Ok(LateDocumentSavedDto {
        id: doc_id,
        document_type_id: input.document_type_id,
        status: AdmissionDocumentStatus::Pending,
        note: None,
        verified_at: None,
    })
}

pub(in crate::modules::late_documents) async fn decide_late_document_tx(
    pool: &PgPool,
    application_id: Uuid,
    document_id: Uuid,
    status: AdmissionDocumentStatus,
    note: Option<&str>,
    admin_id: Uuid,
) -> Result<LateDocumentSavedDto, AppError> {
    let mut tx = pool.begin().await?;
    let found: Option<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT d.id, d.document_type_id, dt.requirement \
         FROM admission_documents d \
         JOIN admission_document_types dt ON dt.id = d.document_type_id \
         JOIN admission_applications a ON a.id = d.application_id \
         WHERE d.id = $1 AND d.application_id = $2 AND a.deleted_at IS NULL \
         FOR UPDATE OF d",
    )
    .bind(document_id)
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((id, document_type_id, req_raw)) = found else {
        return Err(AppError::not_found("Berkas tidak ditemukan"));
    };
    let req = req_raw
        .parse::<AdmissionDocumentRequirement>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if req != AdmissionDocumentRequirement::Later {
        return Err(AppError::conflict(
            "NOT_LATE_DOCUMENT",
            "Berkas ini diperiksa lewat Verifikasi Berkas",
        ));
    }
    let verified_at: jiff_sqlx::Timestamp = sqlx::query_scalar(
        "UPDATE admission_documents \
         SET status = $2, note = $3, verified_by_id = $4, verified_at = NOW(), updated_at = NOW() \
         WHERE id = $1 RETURNING verified_at",
    )
    .bind(id)
    .bind(status.as_str())
    .bind(note)
    .bind(admin_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    let verified_at = verified_at.to_jiff();
    Ok(LateDocumentSavedDto {
        id,
        document_type_id,
        status,
        note: note.map(str::to_owned),
        verified_at: Some(verified_at),
    })
}
