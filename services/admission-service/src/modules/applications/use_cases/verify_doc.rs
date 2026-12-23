use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::applicant::AdmissionDocumentDto;
use crate::modules::applications::domain::dto::{VerifyDocumentRequest, VerifyDocumentStatus};
use crate::modules::applications::repo::commands::verify_doc_tx;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionDocumentStatus;
use crate::state::AdmissionState;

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
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "rejectReason"));
    }

    let db_status = match req.status {
        VerifyDocumentStatus::Approved => AdmissionDocumentStatus::Approved,
        VerifyDocumentStatus::Rejected => AdmissionDocumentStatus::Rejected,
    };
    let updated = verify_doc_tx(
        &state.pool,
        application_id,
        doc_id,
        db_status,
        clean_note.as_deref(),
        admin_id,
    )
    .await?;

    let actor = admin_id.to_string();
    let res_id = updated.id.to_string();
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
    Ok(updated)
}
