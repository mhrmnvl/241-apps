use std::collections::HashSet;

use platform_core::error::{AppError, Refusal};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::applications::accept_application;
use crate::modules::decisions::domain::{
    AcceptManyItemDto, AcceptManyOutcome, AcceptManyRequest, AcceptManyResponseDto,
    CancelDecisionRequest, DecisionOutcomeDto,
};
use crate::modules::decisions::repo::{self, CancelAcceptanceOutcome, CancelRejectionOutcome};
use crate::modules::verification;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionStatus;
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::shared::response::normalize_optional_note;
use crate::state::AdmissionState;

const MAX_BATCH_ACCEPT: usize = 50;

fn dedup_batch_ids(raw: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if raw.is_empty() || raw.len() > MAX_BATCH_ACCEPT {
        return Err(AppError::bad_request("INVALID_SELECTION_SIZE").with("max", MAX_BATCH_ACCEPT));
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

fn accept_refusal(err: AppError, application_id: Uuid) -> Refusal {
    match err {
        AppError::NotFound(refusal) | AppError::Conflict(refusal) => refusal,
        other => {
            tracing::error!(application_id = %application_id, error = %other, "accept-many item failed");
            Refusal::new("PROCESSING_FAILED")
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
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "note")
            .with("max", 1000));
    }
    let ids = dedup_batch_ids(&req.application_ids)?;
    let mut results = Vec::with_capacity(ids.len());
    for application_id in &ids {
        match accept_application(state, *application_id, note.as_deref(), admin_id).await {
            Ok(_) => results.push(AcceptManyItemDto {
                application_id: *application_id,
                outcome: AcceptManyOutcome::Accepted,
                refusal: None,
            }),
            Err(err) => results.push(AcceptManyItemDto {
                application_id: *application_id,
                outcome: AcceptManyOutcome::Skipped,
                refusal: Some(accept_refusal(err, *application_id)),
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

async fn run_cancel_acceptance_repo(
    pool: &PgPool,
    application_id: Uuid,
    reason: &str,
) -> Result<(), AppError> {
    match repo::cancel_acceptance(pool, application_id, reason).await? {
        CancelAcceptanceOutcome::NotFound => Err(AppError::not_found("APPLICANT_NOT_FOUND")),
        CancelAcceptanceOutcome::AlreadyEnrollingOrEnrolled => {
            Err(AppError::conflict("ENROLLMENT_ALREADY_STARTED"))
        }
        CancelAcceptanceOutcome::NotAccepted => Err(AppError::conflict("APPLICATION_NOT_ACCEPTED")),
        CancelAcceptanceOutcome::Cancelled => Ok(()),
    }
}

pub(in crate::modules::decisions) async fn cancel_acceptance(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    req: CancelDecisionRequest,
) -> Result<DecisionOutcomeDto, AppError> {
    let reason = require_trimmed_non_empty(&req.reason, 1000, "cancelReason")?;
    run_cancel_acceptance_repo(&state.pool, application_id, &reason).await?;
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

async fn run_cancel_rejection_repo(
    pool: &PgPool,
    application_id: Uuid,
    reason: &str,
) -> Result<(), AppError> {
    match repo::cancel_rejection(pool, application_id, reason).await? {
        CancelRejectionOutcome::NotFound => Err(AppError::not_found("APPLICANT_NOT_FOUND")),
        CancelRejectionOutcome::NotRejected => Err(AppError::conflict("APPLICATION_NOT_REJECTED")),
        CancelRejectionOutcome::Cancelled => Ok(()),
    }
}

pub(in crate::modules::decisions) async fn cancel_rejection(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    req: CancelDecisionRequest,
) -> Result<DecisionOutcomeDto, AppError> {
    let reason = require_trimmed_non_empty(&req.reason, 1000, "cancelReason")?;
    run_cancel_rejection_repo(&state.pool, application_id, &reason).await?;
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
