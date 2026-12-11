mod handlers;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::document_reviews::domain::dto::{
    DocumentReviewCountsDto, DocumentReviewDto, DocumentReviewMetaDto, DocumentReviewRowDto,
    DocumentReviewSendDto, DocumentReviewSendOutcome, DocumentReviewTab, DocumentSummaryDto,
    ReviewDocumentDto, ReviewDocumentSlotDto, ReviewFileDto, SaveDocumentDecisionRequest,
    SaveDocumentDecisionStatus, SendDocumentReviewRequest,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_get_queue,
        handlers::handle_get_detail,
        handlers::handle_save_decision,
        handlers::handle_send_review
    ),
    components(schemas(
        DocumentReviewTab,
        SaveDocumentDecisionStatus,
        SaveDocumentDecisionRequest,
        SendDocumentReviewRequest,
        DocumentSummaryDto,
        ReviewFileDto,
        ReviewDocumentDto,
        ReviewDocumentSlotDto,
        DocumentReviewDto,
        DocumentReviewRowDto,
        DocumentReviewCountsDto,
        DocumentReviewMetaDto,
        DocumentReviewSendOutcome,
        DocumentReviewSendDto
    ))
)]
pub(crate) struct DocumentReviewsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/document-reviews",
            get(handlers::handle_get_queue),
        )
        .route(
            "/admissions/document-reviews/{applicationId}",
            get(handlers::handle_get_detail),
        )
        .route(
            "/admissions/document-reviews/{applicationId}/documents/{documentId}",
            patch(handlers::handle_save_decision),
        )
        .route(
            "/admissions/document-reviews/{applicationId}/send",
            post(handlers::handle_send_review),
        )
}
