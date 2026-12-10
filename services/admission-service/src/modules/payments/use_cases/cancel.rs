use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::applicant::AdmissionPaymentDto;
use crate::modules::notifications;
use crate::modules::payments::domain::dto::PaymentDecisionDto;
use crate::modules::payments::repo::commands::{
    CancelOutcome, cancel_verification, find_payment_summary,
};
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionNotificationType;
use crate::state::AdmissionState;

fn map_cancel_outcome(outcome: CancelOutcome) -> Result<(AdmissionPaymentDto, bool), AppError> {
    match outcome {
        CancelOutcome::NotFound => Err(AppError::not_found("Data pembayaran tidak ditemukan")),
        CancelOutcome::NotVerified => Err(AppError::conflict(
            "PAYMENT_NOT_VERIFIED",
            "Pembayaran belum diverifikasi",
        )),
        CancelOutcome::Decided => Err(AppError::conflict(
            "APPLICATION_ALREADY_DECIDED",
            "Pembayaran tidak bisa dibatalkan setelah pendaftaran diputuskan",
        )),
        CancelOutcome::Cancelled { payment, reopened } => Ok((*payment, reopened)),
    }
}

pub(in crate::modules::payments) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    application_id: Uuid,
    raw_note: &str,
) -> Result<PaymentDecisionDto, AppError> {
    let note = raw_note.trim();
    if note.is_empty() {
        return Err(AppError::bad_request("Alasan pembatalan wajib diisi"));
    }

    let summary = find_payment_summary(&state.pool, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Data pembayaran tidak ditemukan"))?;

    let outcome = cancel_verification(&state.pool, application_id, summary.id, note).await?;
    let (payment, reopened) = map_cancel_outcome(outcome)?;

    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::Payment,
        "Verifikasi pembayaran dibatalkan",
        &format!(
            "Verifikasi pembayaran Anda dibatalkan panitia. Catatan: {note}. Panitia akan memeriksa kembali."
        ),
    )
    .await?;

    let actor = actor_id.to_string();
    let res_id = payment.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.payment.cancel",
        "admission_payments",
        Some(&res_id),
        Some(json!({
            "applicationId": application_id,
            "note": note,
            "applicationReopened": reopened,
        })),
    )
    .await;

    Ok(PaymentDecisionDto::from(payment))
}
