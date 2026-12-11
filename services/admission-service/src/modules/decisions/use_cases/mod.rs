mod batch_and_cancel;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::applications::{accept_application, reject_application};
use crate::modules::decisions::domain::{
    AcceptDecisionRequest, DecisionMetaDto, DecisionOutcomeDto, DecisionQueueQuery, DecisionRowDto,
    DecisionTab, RejectDecisionRequest,
};
use crate::modules::decisions::repo;
use crate::modules::document_reviews::summarize_documents;
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::shared::response::{QueueResponse, compute_total_pages, normalize_optional_note};
use crate::state::AdmissionState;

pub(in crate::modules::decisions) use batch_and_cancel::{
    accept_many, cancel_acceptance, cancel_rejection,
};

pub(in crate::modules::decisions) async fn get_queue(
    state: &AdmissionState,
    query: DecisionQueueQuery,
) -> Result<QueueResponse<DecisionRowDto, DecisionMetaDto>, AppError> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(20).clamp(1, 1000);
    let offset = (page - 1).saturating_mul(limit);
    let tab = query.tab.unwrap_or(DecisionTab::Waiting);
    let (records, total, counts, required_ids) = repo::find_queue(
        &state.pool,
        tab,
        query.search.as_deref(),
        query.wave_id,
        limit,
        offset,
    )
    .await?;
    let rows = records
        .into_iter()
        .map(|r| DecisionRowDto {
            application_id: r.application_id,
            registration_number: r.registration_number,
            applicant_name: r.applicant_name,
            wave_name: r.wave_name,
            status: r.status,
            submitted_at: r.submitted_at,
            verified_at: r.verified_at,
            decided_at: r.decided_at,
            decision_note: r.decision_note,
            payment_status: r.payment_status,
            summary: summarize_documents(&required_ids, &r.documents),
        })
        .collect();
    Ok(QueueResponse::new(
        rows,
        DecisionMetaDto {
            page,
            limit,
            total,
            total_pages: compute_total_pages(total, limit),
            counts,
        },
    ))
}

pub(in crate::modules::decisions) async fn accept_one(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    req: AcceptDecisionRequest,
) -> Result<DecisionOutcomeDto, AppError> {
    let note = normalize_optional_note(req.note.as_deref());
    if note.as_deref().is_some_and(|n| n.chars().count() > 1000) {
        return Err(AppError::bad_request("Catatan maksimal 1000 karakter"));
    }
    let detail = accept_application(state, application_id, note.as_deref(), admin_id).await?;
    Ok(DecisionOutcomeDto::from(detail))
}

pub(in crate::modules::decisions) async fn reject_one(
    state: &AdmissionState,
    application_id: Uuid,
    admin_id: Uuid,
    req: RejectDecisionRequest,
) -> Result<DecisionOutcomeDto, AppError> {
    let reason = require_trimmed_non_empty(
        &req.reason,
        1000,
        "Alasan penolakan wajib diisi",
        "Alasan penolakan maksimal 1000 karakter",
    )?;
    let detail = reject_application(state, application_id, &reason, admin_id, true).await?;
    Ok(DecisionOutcomeDto::from(detail))
}
