mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::{FileRow, FileSummaryDto, SaveFileRecordInput};
pub(crate) use http::FilesApi;
pub use repo::{count_application_files, save_file_record};

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
