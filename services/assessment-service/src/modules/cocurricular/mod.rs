mod domain;
mod dtos;
mod http;
mod http_activities;
mod http_handlers;
mod repo;
mod repo_activities;
mod use_cases;
mod use_cases_activities;
mod use_cases_classrooms;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::CocurricularApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
