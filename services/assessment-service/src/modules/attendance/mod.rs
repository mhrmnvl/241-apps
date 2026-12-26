mod access;
mod decorate;
mod domain;
mod domain_reports;
mod dto;
mod http;
mod http_crud;
mod http_dto;
mod http_reports;
mod repo;
mod repo_bulk;
mod reports_repo;
mod use_cases;
mod use_cases_reports;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::AttendanceApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
