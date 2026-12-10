use std::collections::HashSet;

use platform_core::error::AppError;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::applications::accept_application;
use crate::modules::decisions::domain::{
    AcceptManyItemDto, AcceptManyOutcome, AcceptManyRequest, AcceptManyResponseDto,
    CancelDecisionRequest, DecisionOutcomeDto,
};
use crate::modules::decisions::repo::{self, CancelAcceptanceOutcome, CancelRejectionOutcome};
use crate::modules::notifications;
use crate::modules::verification;
use crate::shared::audit::record_audit;
use crate::shared::enums::{AdmissionNotificationType, AdmissionStatus};
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::shared::response::normalize_optional_note;
use crate::state::AdmissionState;

const MAX_BATCH_ACCEPT: usize = 50;

fn dedup_batch_ids(raw: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if raw.is_empty() || raw.len() > MAX_BATCH_ACCEPT {
        return Err(AppError::bad_request(format!(
            "Pilih 1 sampai {MAX_BATCH_ACCEPT} pendaftar"
        )));
    }
    let mut seen = HashSet::with_capacity(raw.len());
    let mut unique = Vec::with_capacity(raw.len());
    for id in raw {
        if seen.insert(*id) {
            unique.push(*id);
        }
    }
    Ok(unique)
}

fn map_accept_error(err: &AppError, application_id: Uuid) -> String {
    match err {
        AppError::NotFound { .. } => "Pendaftar tidak ditemukan".to_owned(),
        AppError::Conflict { .. } => "Status pendaftar sudah berubah".to_owned(),
        other => {
            tracing::error!(application_id = %application_id, error = %other, "accept-many item failed");
            "Gagal memproses, coba lagi".to_owned()
        }
    }
}

pub(in crate::modules::decisions) async fn accept_many(
    state: &AdmissionState,
    admin_id: Uuid,
    req: AcceptManyRequest,
) -> Result<AcceptManyResponseDto, AppError> {
    let note = normalize_optional_note(req.note.as_deref());
    if note.as_deref().is_some_and(|n| n.chars().count() > 1000) {
        return Err(AppError::bad_request("Catatan maksimal 1000 karakter"));
    }
    let ids = dedup_batch_ids(&req.application_ids)?;
    let mut results = Vec::with_capacity(ids.len());
    for application_id in &ids {
        match accept_application(state, *application_id, note.as_deref(), admin_id).await {
            Ok(_) => results.push(AcceptManyItemDto {
                application_id: *application_id,
                outcome: AcceptManyOutcome::Accepted,
                reason: None,
            }),
            Err(err) => results.push(AcceptManyItemDto {
                application_id: *application_id,
                outcome: AcceptManyOutcome::Skipped,
                reason: Some(map_accept_error(&err, *application_id)),
            }),
        }
    }
    let actor = admin_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.decision.accept_many",
        "admission_applications",
        None,
        Some(json!({ "count": ids.len() })),
    )
    .await;
    Ok(AcceptManyResponseDto { results })
}

async fn run_cancel_acceptance_repo(pool: &PgPool, application_id: Uuid) -> Result<(), AppError> {
    match repo::cancel_acceptance(pool, application_id).await? {
        CancelAcceptanceOutcome::NotFound => Err(AppError::not_found("Pendaftar tidak ditemukan")),
        CancelAcceptanceOutcome::AlreadyEnrollingOrEnrolled => Err(AppError::conflict(
            "ENROLLMENT_ALREADY_STARTED",
            "Penerimaan tidak bisa dibatalkan setelah proses daftar ulang dimulai",
        )),
        CancelAcceptanceOutcome::NotAccepted => Err(AppError::conflict(
            "APPLICATION_NOT_ACCEPTED",
            "Pendaftar tidak sedang berstatus diterima",
        )),
        CancelAcceptanceOutcome::Cancelled => Ok(()),
    }
}

pub(in crate::modules::decisions) async fn cancel_acceptance(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    req: CancelDecisionRequest,
) -> Result<DecisionOutcomeDto, AppError> {
    let reason = require_trimmed_non_empty(
        &req.reason,
        1000,
        "Alasan pembatalan wajib diisi",
        "Alasan pembatalan maksimal 1000 karakter",
    )?;
    run_cancel_acceptance_repo(&state.pool, application_id).await?;
    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Keputusan penerimaan ditinjau ulang",
        &format!(
            "Panitia meninjau ulang keputusan penerimaan Anda dan akan menyampaikan keputusan berikutnya melalui akun ini. Catatan panitia: {reason}."
        ),
    )
    .await?;
    let actor = admin_id.to_string();
    let res_id = application_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.decision.cancel_acceptance",
        "admission_applications",
        Some(&res_id),
        Some(json!({ "reason": reason })),
    )
    .await;
    Ok(DecisionOutcomeDto {
        application_id,
        status: AdmissionStatus::Verified,
        decided_at: None,
        decision_note: None,
        verified: None,
    })
}

async fn run_cancel_rejection_repo(pool: &PgPool, application_id: Uuid) -> Result<(), AppError> {
    match repo::cancel_rejection(pool, application_id).await? {
        CancelRejectionOutcome::NotFound => Err(AppError::not_found("Pendaftar tidak ditemukan")),
        CancelRejectionOutcome::NotRejected => Err(AppError::conflict(
            "APPLICATION_NOT_REJECTED",
            "Pendaftar tidak sedang berstatus ditolak",
        )),
        CancelRejectionOutcome::Cancelled => Ok(()),
    }
}

pub(in crate::modules::decisions) async fn cancel_rejection(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    req: CancelDecisionRequest,
) -> Result<DecisionOutcomeDto, AppError> {
    let reason = require_trimmed_non_empty(
        &req.reason,
        1000,
        "Alasan pembatalan wajib diisi",
        "Alasan pembatalan maksimal 1000 karakter",
    )?;
    run_cancel_rejection_repo(&state.pool, application_id).await?;
    notifications::notify(
        &state.pool,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Keputusan penolakan ditinjau ulang",
        &format!(
            "Panitia meninjau ulang keputusan penolakan pendaftaran Anda dan akan menyampaikan keputusan berikutnya melalui akun ini. Catatan panitia: {reason}."
        ),
    )
    .await?;
    let verified = verification::verify_when_ready(state, application_id, Some(admin_id)).await;
    let actor = admin_id.to_string();
    let res_id = application_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.decision.cancel_rejection",
        "admission_applications",
        Some(&res_id),
        Some(json!({ "reason": reason, "verified": verified })),
    )
    .await;
    Ok(DecisionOutcomeDto {
        application_id,
        status: if verified {
            AdmissionStatus::Verified
        } else {
            AdmissionStatus::Submitted
        },
        decided_at: None,
        decision_note: None,
        verified: Some(verified),
    })
}
