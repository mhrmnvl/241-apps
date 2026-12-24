use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::time::check_date_range;
use sqlx::PgPool;

use crate::modules::calendars::dtos::SchoolHolidayDto;
use crate::modules::calendars::repo::queries;

const MAX_HOLIDAY_RANGE_DAYS: i64 = 731;

pub(crate) async fn list(
    pool: &PgPool,
    from: Date,
    to: Date,
) -> Result<Vec<SchoolHolidayDto>, AppError> {
    check_date_range(from, to, MAX_HOLIDAY_RANGE_DAYS)?;
    queries::list_school_holidays(pool, from, to).await
}
