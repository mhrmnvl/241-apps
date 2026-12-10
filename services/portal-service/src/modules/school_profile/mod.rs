mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::PortalState;

pub use crate::shared::visibility::extract_editorial_file_ids;
pub(crate) use http::SchoolProfileApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<PortalState> {
    http::upload_router()
}
