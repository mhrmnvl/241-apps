mod domain;
mod dtos;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::DashboardsApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
