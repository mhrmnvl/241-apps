mod access;
mod domain;
mod domain_final;
mod dtos;
mod dtos_final;
mod http;
pub(crate) mod repo;
mod use_cases;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::HomeroomApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
