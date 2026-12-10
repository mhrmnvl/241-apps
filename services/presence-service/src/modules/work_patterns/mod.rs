pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

pub use domain::{ExpansionContext, PatternAssignmentWindow, ResolvedPattern};

use axum::Router;
use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<PresenceState> {
    http::bulk_router()
}

pub async fn resolve_for_user_and_date(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<ResolvedPattern, AppError> {
    use_cases::resolve_for_user_and_date(pool, user_id, date).await
}

pub async fn is_non_working_day(pool: &PgPool, date: NaiveDate) -> Result<bool, AppError> {
    use_cases::is_non_working_day(pool, date).await
}

pub async fn load_expansion_context(
    pool: &PgPool,
    user_id: Uuid,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<ExpansionContext, AppError> {
    use_cases::load_expansion_context(pool, user_id, start, end).await
}

pub async fn count_working_days_in_month(
    pool: &PgPool,
    year: i32,
    month: u32,
) -> Result<i32, AppError> {
    use_cases::count_working_days_in_month(pool, year, month).await
}
