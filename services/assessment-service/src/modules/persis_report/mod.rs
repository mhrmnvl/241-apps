mod class_data;
mod domain;
mod dtos;
mod http;
mod package;
mod repo;
mod roster;
mod status;
mod use_cases;
mod workbook;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::PersisReportApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}

pub(crate) fn package_router() -> Router<AssessmentState> {
    http::package_router()
}
