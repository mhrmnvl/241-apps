mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use domain::{FileSummaryDto, SaveFileRecordInput};
pub(crate) use http::FilesApi;
pub(crate) use repo::save_file_record;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
