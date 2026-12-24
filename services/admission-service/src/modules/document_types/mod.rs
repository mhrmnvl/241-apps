mod domain;
pub(crate) mod dto;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use domain::DocumentTypeRow;
pub(crate) use dto::DocumentTypeSummaryDto;
pub(crate) use http::DocumentTypesApi;
pub(crate) use repo::{find_active_by_code, list_active_document_types};

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AdmissionState> {
    http::bulk_router()
}
