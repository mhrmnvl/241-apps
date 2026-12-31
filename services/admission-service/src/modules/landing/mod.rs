mod defaults;
mod domain;
pub(crate) mod dto;
mod http;
mod repo;
mod schemas;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use http::LandingApi;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<AdmissionState> {
    http::upload_router()
}
