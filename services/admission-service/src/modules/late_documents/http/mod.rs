mod handlers;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::late_documents::domain::dto::{
    DecideLateDocumentRequest, DecideLateDocumentStatus, LateDocumentCountsDto,
    LateDocumentMetaDto, LateDocumentMissingDate, LateDocumentRowDto, LateDocumentSavedDto,
    LateDocumentStatus, LateDocumentStatusFilter, LateDocumentUrgency, LateDocumentYearDto,
    UploadLateDocumentForm,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_late_documents,
        handlers::handle_upload_late_document,
        handlers::handle_decide_late_document
    ),
    components(schemas(
        LateDocumentStatus,
        LateDocumentUrgency,
        LateDocumentStatusFilter,
        DecideLateDocumentStatus,
        DecideLateDocumentRequest,
        UploadLateDocumentForm,
        LateDocumentRowDto,
        LateDocumentYearDto,
        LateDocumentMissingDate,
        LateDocumentCountsDto,
        LateDocumentMetaDto,
        LateDocumentSavedDto
    ))
)]
pub(crate) struct LateDocumentsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/late-documents",
            get(handlers::handle_list_late_documents),
        )
        .route(
            "/admissions/late-documents/{applicationId}/documents/{targetId}",
            patch(handlers::handle_decide_late_document),
        )
}

pub(super) fn upload_router() -> Router<AdmissionState> {
    Router::new().route(
        "/admissions/late-documents/{applicationId}/documents/{targetId}",
        post(handlers::handle_upload_late_document),
    )
}
