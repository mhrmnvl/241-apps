pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::CorrespondenceState;

pub use http::UploadIncomingFileForm;

pub fn router() -> Router<CorrespondenceState> {
    http::router()
}

pub fn upload_router() -> Router<CorrespondenceState> {
    http::upload_router()
}
