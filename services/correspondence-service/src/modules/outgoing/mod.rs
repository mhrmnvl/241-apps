pub mod domain;
pub(crate) mod http;
pub mod number_policy;
mod repo;
pub mod snapshot;
mod use_cases;

use axum::Router;

use crate::state::CorrespondenceState;

pub use http::UploadOutgoingArchiveForm;

pub fn router() -> Router<CorrespondenceState> {
    http::router()
}

pub fn upload_router() -> Router<CorrespondenceState> {
    http::upload_router()
}
