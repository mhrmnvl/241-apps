mod domain;
pub mod dto;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::DocumentTypeRow;
pub use dto::{DocumentTypeDto, DocumentTypeSummaryDto};
pub(crate) use http::DocumentTypesApi;
pub use repo::{
    find_active_by_code, list_active_document_types, list_document_types_for_review,
    list_required_active_type_ids,
};

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AdmissionState> {
    http::bulk_router()
}
