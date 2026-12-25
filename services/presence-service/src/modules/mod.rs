pub mod attendance_periods;
pub mod credentials;
pub mod daily_records;
pub(crate) mod dashboard;
pub mod devices;
pub mod leave;
pub(crate) mod scans;
pub mod work_patterns;

use axum::Router;

use crate::state::PresenceState;

pub fn router() -> Router<PresenceState> {
    Router::new()
        .merge(devices::router())
        .merge(credentials::router())
        .merge(scans::router())
        .merge(daily_records::router())
        .merge(work_patterns::router())
        .merge(attendance_periods::router())
        .merge(leave::router())
        .merge(dashboard::router())
}

pub fn bulk_router() -> Router<PresenceState> {
    Router::new()
        .merge(credentials::bulk_router())
        .merge(scans::bulk_router())
        .merge(daily_records::bulk_router())
        .merge(work_patterns::bulk_router())
}
