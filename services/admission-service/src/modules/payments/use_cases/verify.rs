use platform_core::error::AppError;
use uuid::Uuid;

use super::verify_notify::{finish_payment_rejected, finish_payment_verified};
use crate::modules::applicant::AdmissionPaymentDto;
use crate::modules::payments::domain::dto::{VerifyPaymentInput, VerifyPaymentStatus};
use crate::modules::payments::repo::commands::{
    PaymentSummary, RejectOutcome, find_payment_summary, reject_payment,
};
use crate::modules::payments::repo::verify_tx::{VerifyQuotaOutcome, verify_within_quota};
use crate::shared::enums::AdmissionPaymentStatus;
use crate::shared::time::admission_today;
use crate::state::AdmissionState;

fn clean_note(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn map_quota_failure(outcome: VerifyQuotaOutcome) -> Result<AdmissionPaymentDto, AppError> {
    match outcome {
        VerifyQuotaOutcome::NotFound => Err(AppError::not_found("Data pembayaran tidak ditemukan")),
        VerifyQuotaOutcome::NoProof => Err(AppError::conflict(
            "NO_PAYMENT_PROOF",
            "Bukti pembayaran belum diunggah",
        )),
        VerifyQuotaOutcome::WaveChanged => Err(AppError::conflict(
            "WAVE_CHANGED",
            "Gelombang pendaftar baru saja berubah, silakan ulangi verifikasi",
        )),
        VerifyQuotaOutcome::AlreadyVerified => Err(AppError::conflict(
            "PAYMENT_ALREADY_VERIFIED",
            "Pembayaran sudah diverifikasi",
        )),
        VerifyQuotaOutcome::InvalidStatus => Err(AppError::conflict(
            "PAYMENT_NOT_PENDING",
            "Status pembayaran sudah berubah, hanya pembayaran menunggu verifikasi yang dapat diverifikasi",
        )),
        VerifyQuotaOutcome::Full => Err(AppError::conflict("WAVE_FULL", "Gelombang penuh")),
        VerifyQuotaOutcome::Verified { payment, .. } => Ok(*payment),
    }
}

async fn reject_flow(
    state: &AdmissionState,
    summary: &PaymentSummary,
    input: &VerifyPaymentInput,
    reason: &str,
    audit_action: &str,
) -> Result<AdmissionPaymentDto, AppError> {
    if summary.status == AdmissionPaymentStatus::Verified {
        return Err(AppError::conflict(
            "PAYMENT_ALREADY_VERIFIED",
            "Pembayaran sudah diverifikasi, batalkan verifikasi terlebih dahulu",
        ));
    }
    let updated = match reject_payment(
        &state.pool,
        input.application_id,
        summary.id,
        reason,
        input.admin_id,
    )
    .await?
    {
        RejectOutcome::NotFound => {
            return Err(AppError::not_found("Data pembayaran tidak ditemukan"));
        }
        RejectOutcome::AlreadyVerified => {
            return Err(AppError::conflict(
                "PAYMENT_ALREADY_VERIFIED",
                "Pembayaran sudah diverifikasi, batalkan verifikasi terlebih dahulu",
            ));
        }
        RejectOutcome::InvalidStatus => {
            return Err(AppError::conflict(
                "PAYMENT_NOT_PENDING",
                "Status pembayaran sudah berubah, hanya pembayaran menunggu verifikasi yang dapat ditolak",
            ));
        }
        RejectOutcome::Rejected(payment) => *payment,
    };
    finish_payment_rejected(
        state,
        input.application_id,
        input.admin_id,
        &updated,
        reason,
        audit_action,
    )
    .await?;
    Ok(updated)
}

async fn approve_flow(
    state: &AdmissionState,
    payment_id: Uuid,
    input: &VerifyPaymentInput,
    note: Option<&str>,
    audit_action: &str,
) -> Result<AdmissionPaymentDto, AppError> {
    let today = admission_today(state.tz);
    let outcome = verify_within_quota(
        &state.pool,
        today,
        input.application_id,
        payment_id,
        note,
        input.admin_id,
    )
    .await?;
    let VerifyQuotaOutcome::Verified {
        payment,
        moved_application_ids,
        target_wave,
    } = outcome
    else {
        return map_quota_failure(outcome);
    };

    let payment = *payment;
    finish_payment_verified(
        state,
        input.application_id,
        input.admin_id,
        &payment,
        &moved_application_ids,
        target_wave.as_ref(),
        audit_action,
    )
    .await?;
    Ok(payment)
}

pub(in crate::modules::payments) async fn verify_with_audit(
    state: &AdmissionState,
    input: VerifyPaymentInput,
    audit_action: &str,
) -> Result<AdmissionPaymentDto, AppError> {
    let cleaned = clean_note(input.note.as_deref());
    if input.status == VerifyPaymentStatus::Rejected && cleaned.is_none() {
        return Err(AppError::bad_request(
            "Alasan penolakan pembayaran wajib diisi",
        ));
    }

    let summary = find_payment_summary(&state.pool, input.application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Data pembayaran tidak ditemukan"))?;
    if summary.status == AdmissionPaymentStatus::Unpaid || summary.proof_file_id.is_none() {
        return Err(AppError::conflict(
            "NO_PAYMENT_PROOF",
            "Bukti pembayaran belum diunggah",
        ));
    }

    if input.status == VerifyPaymentStatus::Rejected {
        let reason = cleaned.as_deref().unwrap_or("");
        return reject_flow(state, &summary, &input, reason, audit_action).await;
    }

    approve_flow(state, summary.id, &input, cleaned.as_deref(), audit_action).await
}

pub async fn verify_payment(
    state: &AdmissionState,
    input: VerifyPaymentInput,
) -> Result<AdmissionPaymentDto, AppError> {
    verify_with_audit(state, input, "admission.payment.verify").await
}
