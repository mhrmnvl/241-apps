pub mod cipher;
pub mod domain;
mod domain_match;
mod domain_naming;
mod dtos;
pub mod dtos_push;
pub mod gateway;
pub mod gateway_form;
pub mod gateway_html;
pub mod gateway_http;
mod gateway_http_ops;
mod gateway_http_transport;
mod http;
pub mod match_class;
mod plan_select;
pub mod plan_sheets;
mod plan_sumatif;
pub mod push_lock;
pub mod repo;
pub mod report_rows;
mod report_rows_types;
pub mod use_cases;
mod workbook_builder;
mod workbook_reader;
mod xml_patch;
mod xml_sheet;
mod xml_text;
mod xml_values;
mod zip_archive;
mod zip_patcher;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::RdmApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}

pub(crate) fn upload_router() -> Router<AssessmentState> {
    http::upload_router()
}
