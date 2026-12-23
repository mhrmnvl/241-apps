mod send;

use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use serde_json::json;
use uuid::Uuid;

use crate::modules::document_reviews::domain::dto::{
    DocumentReviewDto, DocumentReviewMetaDto, DocumentReviewQuery, DocumentReviewRowDto,
    DocumentReviewTab, ReviewDocumentDto, SaveDocumentDecisionRequest, SaveDocumentDecisionStatus,
};
use crate::modules::document_reviews::domain::policies::summarize_documents;
use crate::modules::document_reviews::repo::{self, SaveDecisionInput, SaveDecisionOutcome};
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionStatus;
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::shared::response::{QueueResponse, compute_total_pages};
use crate::state::AdmissionState;

pub(in crate::modules::document_reviews) use send::send_review;

pub(in crate::modules::document_reviews) async fn get_queue(
    state: &AdmissionState,
    query: DocumentReviewQuery,
) -> Result<QueueResponse<DocumentReviewRowDto, DocumentReviewMetaDto>, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let tab = query.tab.unwrap_or(DocumentReviewTab::Waiting);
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
        .map(|r| DocumentReviewRowDto {
            application_id: r.application_id,
            registration_number: r.registration_number,
            applicant_name: r.applicant_name,
            wave_name: r.wave_name,
            status: r.status,
            revision_note: r.revision_note,
            submitted_at: r.submitted_at,
            summary: summarize_documents(&required_ids, &r.documents),
        })
        .collect();
    Ok(QueueResponse::new(
        rows,
        DocumentReviewMetaDto {
            page,
            limit,
            total,
            total_pages: compute_total_pages(total, limit),
            counts,
        },
    ))
}

pub(in crate::modules::document_reviews) async fn get_detail(
    state: &AdmissionState,
    application_id: Uuid,
) -> Result<DocumentReviewDto, AppError> {
    repo::find_context(&state.pool, application_id)
        .await?
        .filter(|d| d.status != AdmissionStatus::Draft)
        .ok_or_else(|| AppError::not_found("APPLICANT_NOT_FOUND"))
}

fn map_save_outcome(outcome: SaveDecisionOutcome) -> Result<ReviewDocumentDto, AppError> {
    match outcome {
        SaveDecisionOutcome::Saved(doc) => Ok(doc),
        SaveDecisionOutcome::NotFound => Err(AppError::not_found("FILE_NOT_FOUND")),
        SaveDecisionOutcome::LaterType => Err(AppError::conflict("LATE_DOCUMENT_SEPARATE")),
        SaveDecisionOutcome::NotSubmitted => Err(AppError::conflict("APPLICATION_NOT_SUBMITTED")),
    }
}

pub(in crate::modules::document_reviews) async fn save_decision(
    state: &AdmissionState,
    application_id: Uuid,
    document_id: Uuid,
    admin_id: Uuid,
    req: SaveDocumentDecisionRequest,
) -> Result<ReviewDocumentDto, AppError> {
    let note = match req.status {
        SaveDocumentDecisionStatus::Rejected => Some(require_trimmed_non_empty(
            req.note.as_deref().unwrap_or_default(),
            1000,
            "rejectReason",
        )?),
        SaveDocumentDecisionStatus::Approved => None,
    };
    let doc = map_save_outcome(
        repo::save_decision(
            &state.pool,
            &SaveDecisionInput {
                application_id,
                document_id,
                status: req.status,
                note,
                admin_id,
            },
        )
        .await?,
    )?;
    let actor = admin_id.to_string();
    let res_id = doc.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.document_review.decide",
        "admission_documents",
        Some(&res_id),
        Some(json!({ "applicationId": application_id, "status": doc.status })),
    )
    .await;
    Ok(doc)
}
