mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::{NotificationDto, NotificationListMeta, NotificationRow, NotificationsReadDto};
pub(crate) use http::NotificationsApi;
pub use repo::create_notification_in_tx;
pub use use_cases::{notify, notify_scope};

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
