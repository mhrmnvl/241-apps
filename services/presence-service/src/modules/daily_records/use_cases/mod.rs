pub(super) mod create;
pub(super) mod detail;
pub(super) mod internal;
pub(super) mod list;
pub(super) mod mine;
pub(super) mod recap;
pub(super) mod update;

use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{ArrivalVerdict, evaluate_arrival, evaluate_departure};
use crate::modules::work_patterns::ResolvedPattern;
use crate::modules::{credentials, work_patterns};
use crate::shared::date::month_bounds;

async fn load_day_context(
    pool: &PgPool,
    tz: Tz,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<(ResolvedPattern, bool, bool), AppError> {
    let pattern = work_patterns::resolve_for_user_and_date(pool, user_id, date).await?;
    let is_holiday = if pattern.is_working_day {
        work_patterns::is_non_working_day(pool, date).await?
    } else {
        false
    };
    let valid_cred = if pattern.is_working_day && !is_holiday {
        credentials::was_valid_on_date(pool, user_id, date, tz).await?
    } else {
        false
    };
    Ok((pattern, is_holiday, valid_cred))
}

pub(super) async fn judge_arrival(
    pool: &PgPool,
    tz: Tz,
    user_id: Uuid,
    date: NaiveDate,
    arrived_at: DateTime<Utc>,
) -> Result<ArrivalVerdict, AppError> {
    let (pattern, is_holiday, valid_cred) = load_day_context(pool, tz, user_id, date).await?;
    evaluate_arrival(&pattern, is_holiday, valid_cred, arrived_at, tz)
}

pub(super) async fn judge_departure(
    pool: &PgPool,
    tz: Tz,
    user_id: Uuid,
    date: NaiveDate,
    left_at: DateTime<Utc>,
) -> Result<i32, AppError> {
    let (pattern, is_holiday, valid_cred) = load_day_context(pool, tz, user_id, date).await?;
    evaluate_departure(&pattern, is_holiday, valid_cred, left_at, tz)
}

pub(super) fn parse_period_bounds(
    year: i32,
    month: i32,
) -> Result<(NaiveDate, NaiveDate, u32), AppError> {
    let Ok(month_u32) = u32::try_from(month) else {
        return Err(AppError::bad_request_code(
            "INVALID_PERIOD",
            "Tahun harus antara 2000..=2100 dan bulan antara 1..=12",
        ));
    };
    let (first, last) = month_bounds(year, month_u32)?;
    Ok((first, last, month_u32))
}
