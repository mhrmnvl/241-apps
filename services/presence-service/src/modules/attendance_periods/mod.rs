pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

pub use domain::{AttendancePeriodDto, AttendancePeriodStatus, PeriodClosedDto};

use axum::Router;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};

use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub async fn find_status(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<AttendancePeriodStatus, AppError> {
    repo::queries::find_status(pool, year, month).await
}

pub async fn find_kept_working_days(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<Option<i32>, AppError> {
    repo::queries::find_kept_working_days(pool, year, month).await
}

pub async fn is_closed(pool: &PgPool, year: i32, month: i32) -> Result<bool, AppError> {
    Ok(find_status(pool, year, month).await? == AttendancePeriodStatus::Closed)
}

pub async fn any_period_closed(pool: &PgPool, months: &[(i32, i32)]) -> Result<bool, AppError> {
    repo::queries::any_period_closed(pool, months).await
}

pub(crate) async fn lock_periods_shared_and_check_closed_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    months: &[(i32, i32)],
) -> Result<bool, AppError> {
    repo::commands::lock_periods_shared_and_check_closed_in_tx(tx, months).await
}
