mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use http::EnrollmentsApi;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AdmissionState> {
    http::bulk_router()
}
