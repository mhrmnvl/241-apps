mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use http::NotificationsApi;
pub(crate) use repo::create_notification_in_tx;
pub(crate) use use_cases::{notify_best_effort, notify_scope_in_tx};

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
