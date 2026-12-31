pub mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::PortalState;

pub use domain::{FileRow, PortalFileResponseDto};
pub(crate) use http::FilesApi;
pub use use_cases::{
    assert_active_file_tx, assert_active_files_tx, assert_active_image_files_tx,
    assert_active_pdf_files_tx, find_active_file_by_id, upload_portal_file,
};

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<PortalState> {
    http::upload_router()
}
