mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use http::LateDocumentsApi;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<AdmissionState> {
    http::upload_router()
}
