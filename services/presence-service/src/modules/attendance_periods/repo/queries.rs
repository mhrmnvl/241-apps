use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use super::super::domain::{
    AttendancePeriodDto, AttendancePeriodStatus, IncompleteRecord, deduplicate_months,
};
use super::{AttendancePeriodRow, IncompletePage, PERIOD_COLUMNS};

#[derive(FromRow)]
struct IncompleteRow {
    user_id: Uuid,
    date: jiff_sqlx::Date,
    total_count: i64,
}

pub(in crate::modules::attendance_periods) async fn list_periods(
    pool: &PgPool,
    year: Option<i32>,
) -> Result<Vec<AttendancePeriodDto>, AppError> {
    let sql = format!(
        "SELECT {PERIOD_COLUMNS} FROM attendance_periods \
         WHERE ($1::int4 IS NULL OR year = $1) \
         ORDER BY year DESC, month DESC, id ASC"
    );
    let rows: Vec<AttendancePeriodRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(year)
        .fetch_all(pool)
        .await?;
    rows.into_iter()
        .map(AttendancePeriodDto::try_from)
        .collect()
}

pub(in crate::modules::attendance_periods) async fn find_status(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<AttendancePeriodStatus, AppError> {
    let raw: Option<String> =
        sqlx::query_scalar("SELECT status FROM attendance_periods WHERE year = $1 AND month = $2")
            .bind(year)
            .bind(month)
            .fetch_optional(pool)
            .await?;
    match raw {
        Some(val) => AttendancePeriodStatus::parse_db(&val),
        None => Ok(AttendancePeriodStatus::Open),
    }
}

pub(in crate::modules::attendance_periods) async fn find_kept_working_days(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<Option<i32>, AppError> {
    let kept: Option<Option<i32>> = sqlx::query_scalar(
        "SELECT working_days FROM attendance_periods \
         WHERE year = $1 AND month = $2 AND status = 'CLOSED'",
    )
    .bind(year)
    .bind(month)
    .fetch_optional(pool)
    .await?;
    Ok(kept.flatten())
}

pub(in crate::modules::attendance_periods) async fn any_period_closed(
    pool: &PgPool,
    months: &[(i32, i32)],
) -> Result<bool, AppError> {
    if months.is_empty() {
        return Ok(false);
    }
    let (years, month_nums) = deduplicate_months(months);
    let closed: bool = sqlx::query_scalar(
        "SELECT EXISTS(\
            SELECT 1 FROM attendance_periods ap \
            JOIN UNNEST($1::int4[], $2::int4[]) AS m(year, month) \
              ON ap.year = m.year AND ap.month = m.month \
            WHERE ap.status = 'CLOSED'\
        )",
    )
    .bind(&years)
    .bind(&month_nums)
    .fetch_one(pool)
    .await?;
    Ok(closed)
}

pub(super) async fn query_incomplete<'e, E>(
    executor: E,
    first: Date,
    last: Date,
) -> Result<IncompletePage, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<IncompleteRow> = sqlx::query_as(
        "SELECT user_id, date, COUNT(*) OVER() AS total_count \
         FROM daily_presences \
         WHERE deleted_at IS NULL \
           AND date BETWEEN $1 AND $2 \
           AND check_in_at IS NOT NULL \
           AND check_out_at IS NULL \
           AND status IN ('PRESENT', 'LATE') \
         ORDER BY date ASC, id ASC \
         LIMIT 10",
    )
    .bind(jiff_sqlx::Date::from(first))
    .bind(jiff_sqlx::Date::from(last))
    .fetch_all(executor)
    .await?;
    let total = rows.first().map_or(0, |row| row.total_count);
    let sample = rows
        .into_iter()
        .map(|row| IncompleteRecord {
            user_id: row.user_id,
            date: row.date.to_jiff(),
        })
        .collect();
    Ok(IncompletePage { sample, total })
}

pub(in crate::modules::attendance_periods) async fn find_incomplete(
    pool: &PgPool,
    first: Date,
    last: Date,
) -> Result<IncompletePage, AppError> {
    query_incomplete(pool, first, last).await
}
