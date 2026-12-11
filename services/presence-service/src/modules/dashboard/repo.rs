use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};

use super::domain::TodayStatusCounts;

#[derive(FromRow)]
struct StatusCountsRow {
    present: i64,
    late: i64,
    on_leave: i64,
    not_expected: i64,
}

pub(super) async fn count_employee_statuses_for_date(
    pool: &PgPool,
    date: Date,
) -> Result<TodayStatusCounts, AppError> {
    let row: StatusCountsRow = sqlx::query_as(
        "SELECT \
           COUNT(*) FILTER (WHERE status = 'PRESENT') AS present, \
           COUNT(*) FILTER (WHERE status = 'LATE') AS late, \
           COUNT(*) FILTER (WHERE status IN ('ON_LEAVE', 'OFFICIAL_DUTY')) AS on_leave, \
           COUNT(*) FILTER (WHERE status = 'NOT_EXPECTED') AS not_expected \
         FROM daily_presences \
         WHERE date = $1 AND subject_type = 'EMPLOYEE' AND deleted_at IS NULL",
    )
    .bind(jiff_sqlx::Date::from(date))
    .fetch_one(pool)
    .await?;

    Ok(TodayStatusCounts {
        present: row.present,
        late: row.late,
        on_leave: row.on_leave,
        not_expected: row.not_expected,
    })
}
