use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::applicant::AdmissionDocumentDto;
use crate::modules::applications::domain::dto::{VerifyDocumentRequest, VerifyDocumentStatus};
use crate::modules::applications::repo::commands::{find_doc_for_verify, update_doc_verification};
use crate::modules::notifications;
use crate::shared::audit::record_audit;
use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionNotificationType,
};
use crate::state::AdmissionState;

async fn notify_and_audit_doc(
    state: &AdmissionState,
    application_id: Uuid,
    doc_id: Uuid,
    doc_name: &str,
    db_status: AdmissionDocumentStatus,
    clean_note: Option<&str>,
    admin_id: Uuid,
) -> Result<(), AppError> {
    let (title, message) = if db_status == AdmissionDocumentStatus::Approved {
        (
            format!("Berkas {doc_name} disetujui"),
            format!("Berkas {doc_name} Anda telah diperiksa dan disetujui panitia."),
        )
    } else {
        let reason = clean_note.unwrap_or("");
        (
            format!("Berkas {doc_name} perlu diunggah ulang"),
            format!(
                "Berkas {doc_name} belum dapat kami terima. Catatan panitia: {reason}. Silakan unggah ulang berkas yang sesuai."
            ),
        )
    };
    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::Document,
        &title,
        &message,
    )
    .await?;

    let actor = admin_id.to_string();
    let res_id = doc_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.document.verify",
        "admission_documents",
        Some(&res_id),
        Some(json!({
            "applicationId": application_id,
            "status": db_status,
            "note": clean_note,
        })),
    )
    .await;
    Ok(())
}

pub(in crate::modules::applications) async fn execute(
    state: &AdmissionState,
    application_id: Uuid,
    doc_id: Uuid,
    admin_id: Uuid,
    req: VerifyDocumentRequest,
) -> Result<AdmissionDocumentDto, AppError> {
    let clean_note = req
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if req.status == VerifyDocumentStatus::Rejected && clean_note.is_none() {
        return Err(AppError::bad_request("Alasan penolakan berkas wajib diisi"));
    }

    let target = find_doc_for_verify(&state.pool, application_id, doc_id)
        .await?
        .ok_or_else(|| AppError::not_found("Berkas tidak ditemukan"))?;
    if target.requirement == AdmissionDocumentRequirement::Later {
        return Err(AppError::conflict(
            "LATE_DOCUMENT_SEPARATE",
            "Berkas susulan diperiksa lewat menu Berkas Susulan",
        ));
    }

    let db_status = match req.status {
        VerifyDocumentStatus::Approved => AdmissionDocumentStatus::Approved,
        VerifyDocumentStatus::Rejected => AdmissionDocumentStatus::Rejected,
    };
    let updated = update_doc_verification(
        &state.pool,
        target.id,
        db_status,
        clean_note.as_deref(),
        admin_id,
    )
    .await?;

    notify_and_audit_doc(
        state,
        application_id,
        target.id,
        &target.doc_type_name,
        db_status,
        clean_note.as_deref(),
        admin_id,
    )
    .await?;
    Ok(updated)
}
