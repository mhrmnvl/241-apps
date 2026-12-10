use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::get_detail;
use crate::modules::document_reviews::domain::dto::{
    DocumentReviewDto, DocumentReviewSendDto, DocumentReviewSendOutcome, SendDocumentReviewRequest,
};
use crate::modules::document_reviews::domain::policies::{SendDoc, SendPlan, SendType, plan_send};
use crate::modules::document_reviews::repo;
use crate::modules::notifications;
use crate::modules::verification;
use crate::shared::audit::record_audit;
use crate::shared::enums::{AdmissionNotificationType, AdmissionStatus};
use crate::state::AdmissionState;

fn build_plan(context: &DocumentReviewDto, data_note: Option<&str>) -> SendPlan {
    let types: Vec<SendType> = context
        .slots
        .iter()
        .map(|s| SendType {
            id: s.document_type_id,
            name: s.name.clone(),
            is_required: s.is_required,
        })
        .collect();
    let docs: Vec<SendDoc> = context
        .slots
        .iter()
        .filter_map(|s| {
            s.document.as_ref().map(|d| SendDoc {
                document_type_id: s.document_type_id,
                status: d.status,
                note: d.note.clone(),
            })
        })
        .collect();
    plan_send(&types, &docs, data_note)
}

async fn finish_revision_send(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    revision_note: &str,
) -> Result<DocumentReviewSendDto, AppError> {
    if !repo::mark_revision_needed(&state.pool, application_id, revision_note).await? {
        return Err(AppError::conflict(
            "APPLICATION_CHANGED",
            "Pendaftaran berubah saat Anda bekerja, muat ulang dan coba lagi",
        ));
    }
    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Formulir perlu diperbaiki",
        &format!(
            "Panitia mengembalikan formulir Anda untuk diperbaiki.\n{revision_note}\nSetelah diperbaiki, kirim kembali formulir Anda."
        ),
    )
    .await?;
    let actor = admin_id.to_string();
    let res_id = application_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.document_review.send",
        "admission_applications",
        Some(&res_id),
        Some(json!({ "outcome": "REVISION_REQUESTED" })),
    )
    .await;
    Ok(DocumentReviewSendDto {
        status: AdmissionStatus::RevisionNeeded,
        outcome: DocumentReviewSendOutcome::RevisionRequested,
        verified: false,
    })
}

async fn finish_approved_send(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
) -> Result<DocumentReviewSendDto, AppError> {
    if !repo::record_approval(&state.pool, application_id).await? {
        return Err(AppError::conflict(
            "REVIEW_ALREADY_SENT",
            "Hasil pemeriksaan sudah dikirim atau berkas berubah, muat ulang dan coba lagi",
        ));
    }
    let verified = verification::verify_when_ready(state, application_id, Some(admin_id)).await;
    let actor = admin_id.to_string();
    let res_id = application_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.document_review.send",
        "admission_applications",
        Some(&res_id),
        Some(json!({ "outcome": "APPROVED", "verified": verified })),
    )
    .await;
    Ok(DocumentReviewSendDto {
        status: if verified {
            AdmissionStatus::Verified
        } else {
            AdmissionStatus::Submitted
        },
        outcome: DocumentReviewSendOutcome::Approved,
        verified,
    })
}

pub(in crate::modules::document_reviews) async fn send_review(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    req: SendDocumentReviewRequest,
) -> Result<DocumentReviewSendDto, AppError> {
    if req
        .data_note
        .as_deref()
        .is_some_and(|n| n.chars().count() > 2000)
    {
        return Err(AppError::bad_request("Catatan data maksimal 2000 karakter"));
    }
    let context = get_detail(state, application_id).await?;
    if context.status != AdmissionStatus::Submitted {
        return Err(AppError::conflict(
            "APPLICATION_NOT_SUBMITTED",
            "Hasil pemeriksaan hanya bisa dikirim selama pendaftaran menunggu pemeriksaan",
        ));
    }
    match build_plan(&context, req.data_note.as_deref()) {
        SendPlan::Blocked => Err(AppError::conflict(
            "DOCUMENTS_UNDECIDED",
            "Masih ada berkas wajib yang belum diputuskan atau belum diunggah",
        )),
        SendPlan::Revision { revision_note } => {
            finish_revision_send(state, application_id, admin_id, &revision_note).await
        }
        SendPlan::Approved => finish_approved_send(state, application_id, admin_id).await,
    }
}
