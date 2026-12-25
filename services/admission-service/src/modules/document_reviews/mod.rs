mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use domain::dto::DocumentSummaryDto;
pub(crate) use domain::policies::summarize_documents;
pub(crate) use http::DocumentReviewsApi;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
