pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::CounselingState;

pub(crate) use domain::EthicsSeverity;

pub(crate) fn router() -> Router<CounselingState> {
    http::router()
}
