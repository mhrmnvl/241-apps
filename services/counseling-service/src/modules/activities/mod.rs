mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::CounselingState;

pub(crate) use domain::{ActivityCategory, ActivityStatus};

pub(crate) fn router() -> Router<CounselingState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<CounselingState> {
    http::upload_router()
}
