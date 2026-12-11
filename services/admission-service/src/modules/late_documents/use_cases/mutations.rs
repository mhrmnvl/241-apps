use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::late_documents::domain::dto::{
    DecideLateDocumentRequest, DecideLateDocumentStatus, LateDocumentSavedDto,
};
use crate::modules::late_documents::domain::policy::TRACKED_STATUSES;
use crate::modules::late_documents::repo::{self, SaveLateDocumentDbInput};
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionDocumentStatus;
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::shared::upload::{UploadedFile, validate_admission_document};
use crate::state::AdmissionState;

async fn best_effort_delete_s3(state: &AdmissionState, key: &str) {
    if let Err(err) = state.storage.delete(key).await {
        tracing::warn!(storage_key = %key, error = %err, "failed to delete orphaned late document S3 object");
    }
}

async fn validate_late_upload_target(
    state: &AdmissionState,
    application_id: Uuid,
    document_type_id: Uuid,
    file: (String, Vec<u8>),
) -> Result<(UploadedFile, i32, String), AppError> {
    let uploaded = validate_admission_document(&file.0, file.1)?;
    let size_bytes = i32::try_from(uploaded.size_bytes)
        .map_err(|_| AppError::bad_request("Ukuran berkas melebihi batas"))?;
    let pair = repo::find_pair(&state.pool, application_id, document_type_id)
        .await?
        .ok_or_else(|| AppError::not_found("Berkas susulan tidak ditemukan"))?;
    if !TRACKED_STATUSES.contains(&pair.application_status) {
        return Err(AppError::conflict(
            "LATE_DOCUMENT_NOT_TRACKED",
            "Pendaftaran ini belum bisa menerima berkas susulan",
        ));
    }
    if pair
        .document
        .as_ref()
        .is_some_and(|d| d.status == AdmissionDocumentStatus::Approved)
    {
        return Err(AppError::conflict(
            "LATE_DOCUMENT_APPROVED",
            "Berkas sudah disetujui, tolak dulu bila perlu diganti",
        ));
    }
    Ok((uploaded, size_bytes, pair.document_type.code))
}

pub(in crate::modules::late_documents) async fn upload_late_document(
    state: &AdmissionState,
    application_id: Uuid,
    document_type_id: Uuid,
    admin_id: Uuid,
    file: (String, Vec<u8>),
) -> Result<LateDocumentSavedDto, AppError> {
    let (uploaded, size_bytes, type_code) =
        validate_late_upload_target(state, application_id, document_type_id, file).await?;
    let filename = format!("{}.{}", Uuid::new_v4(), uploaded.extension);
    let storage_key = format!("admission/documents/{type_code}/{filename}");
    state
        .storage
        .put(&storage_key, uploaded.bytes, uploaded.mime_type)
        .await?;
    let db_input = SaveLateDocumentDbInput {
        application_id,
        document_type_id,
        uploaded_by: admin_id,
        filename,
        original_name: uploaded.original_name,
        mime_type: uploaded.mime_type.to_owned(),
        size_bytes,
        storage_key: storage_key.clone(),
    };
    let saved = match repo::save_late_document_tx(&state.pool, &db_input).await {
        Ok(saved) => saved,
        Err(err) => {
            best_effort_delete_s3(state, &storage_key).await;
            return Err(err);
        }
    };
    let actor = admin_id.to_string();
    let res_id = saved.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.late_document.upload",
        "admission_documents",
        Some(&res_id),
        Some(json!({ "applicationId": application_id, "documentTypeId": document_type_id })),
    )
    .await;
    Ok(saved)
}

pub(in crate::modules::late_documents) async fn decide_late_document(
    state: &AdmissionState,
    application_id: Uuid,
    document_id: Uuid,
    admin_id: Uuid,
    req: DecideLateDocumentRequest,
) -> Result<LateDocumentSavedDto, AppError> {
    let note = match req.status {
        DecideLateDocumentStatus::Rejected => Some(require_trimmed_non_empty(
            req.note.as_deref().unwrap_or_default(),
            500,
            "Alasan penolakan berkas wajib diisi",
            "Alasan penolakan maksimal 500 karakter",
        )?),
        DecideLateDocumentStatus::Approved => None,
    };
    let db_status = match req.status {
        DecideLateDocumentStatus::Approved => AdmissionDocumentStatus::Approved,
        DecideLateDocumentStatus::Rejected => AdmissionDocumentStatus::Rejected,
    };
    let saved = repo::decide_late_document_tx(
        &state.pool,
        application_id,
        document_id,
        db_status,
        note.as_deref(),
        admin_id,
    )
    .await?;
    let actor = admin_id.to_string();
    let res_id = saved.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.late_document.decide",
        "admission_documents",
        Some(&res_id),
        Some(json!({ "applicationId": application_id, "status": saved.status, "note": note })),
    )
    .await;
    Ok(saved)
}
