mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::dto::DocumentSummaryDto;
pub use domain::policies::summarize_documents;
pub(crate) use http::DocumentReviewsApi;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
