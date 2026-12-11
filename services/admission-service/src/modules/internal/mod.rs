mod domain;
mod http;
mod query;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use http::InternalApi;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
