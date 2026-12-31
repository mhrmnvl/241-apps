mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;
use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::PgPool;

use crate::state::PortalState;

pub(crate) use http::EmployeeMessagesApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

pub async fn normalize_due_scheduled(pool: &PgPool, now: Timestamp) -> Result<u64, AppError> {
    use_cases::normalize_due_scheduled(pool, now).await
}
