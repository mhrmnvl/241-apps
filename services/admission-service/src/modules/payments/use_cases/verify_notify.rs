use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::applicant::AdmissionPaymentDto;
use crate::modules::notifications;
use crate::modules::payments::repo::rollover::TargetWaveSummary;
use crate::modules::verification;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionNotificationType;
use crate::shared::http_utils::format_rupiah_id;
use crate::state::AdmissionState;

async fn notify_rollover(
    state: &AdmissionState,
    moved_ids: &[Uuid],
    target: &TargetWaveSummary,
) -> Result<(), AppError> {
    if moved_ids.is_empty() {
        return Ok(());
    }
    let fee = format_rupiah_id(target.registration_fee);
    let title = format!("Anda dipindahkan ke {}", target.name);
    let message = format!(
        "Kuota gelombang sebelumnya sudah penuh, sehingga pendaftaran Anda dipindahkan ke {}. Biaya pendaftaran menjadi {}. Bila bukti transfer Anda tidak sesuai, panitia akan meminta Anda mengunggah ulang.",
        target.name, fee
    );
    for application_id in moved_ids {
        notifications::notify(
            &state.pool,
            *application_id,
            AdmissionNotificationType::General,
            &title,
            &message,
        )
        .await?;
    }
    Ok(())
}

pub(super) async fn finish_payment_rejected(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    payment: &AdmissionPaymentDto,
    reason: &str,
    audit_action: &str,
) -> Result<(), AppError> {
    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::Payment,
        "Bukti pembayaran perlu diunggah ulang",
        &format!(
            "Bukti pembayaran Anda belum dapat kami terima. Catatan panitia: {reason}. Silakan unggah ulang bukti transfer yang sesuai."
        ),
    )
    .await?;
    let actor = admin_id.to_string();
    let res_id = payment.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        audit_action,
        "admission_payments",
        Some(&res_id),
        Some(json!({ "applicationId": application_id, "status": "REJECTED", "note": reason })),
    )
    .await;
    Ok(())
}

pub(super) async fn finish_payment_verified(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    payment: &AdmissionPaymentDto,
    moved_ids: &[Uuid],
    target_wave: Option<&TargetWaveSummary>,
    audit_action: &str,
) -> Result<(), AppError> {
    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::Payment,
        "Pembayaran terverifikasi",
        "Pembayaran biaya pendaftaran Anda telah diverifikasi panitia.",
    )
    .await?;
    if let Some(target) = target_wave {
        notify_rollover(state, moved_ids, target).await?;
    }
    let _ = verification::verify_when_ready(state, application_id, Some(admin_id)).await;

    let actor = admin_id.to_string();
    let res_id = payment.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        audit_action,
        "admission_payments",
        Some(&res_id),
        Some(json!({
            "applicationId": application_id,
            "status": "VERIFIED",
            "movedCount": moved_ids.len(),
        })),
    )
    .await;
    Ok(())
}
