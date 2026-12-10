pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

pub use domain::{AttendancePeriodDto, AttendancePeriodStatus, PeriodClosedDto};

use axum::Router;
use platform_core::error::AppError;
use sqlx::PgPool;

use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub async fn find_status(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<AttendancePeriodStatus, AppError> {
    repo::find_status(pool, year, month).await
}

pub async fn is_closed(pool: &PgPool, year: i32, month: i32) -> Result<bool, AppError> {
    Ok(find_status(pool, year, month).await? == AttendancePeriodStatus::Closed)
}

pub async fn any_period_closed(pool: &PgPool, months: &[(i32, i32)]) -> Result<bool, AppError> {
    repo::any_period_closed(pool, months).await
}
