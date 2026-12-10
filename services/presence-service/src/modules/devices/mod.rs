pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub async fn touch_last_seen(
    pool: &PgPool,
    device_id: Uuid,
    at: DateTime<Utc>,
) -> Result<(), AppError> {
    repo::touch_last_seen(pool, device_id, at).await
}
