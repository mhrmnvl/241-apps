use std::collections::HashSet;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::ValidatedHolidayInput;
use super::super::http::dto::NonWorkingDayDto;

const HOLIDAY_COLUMNS: &str = "id, date, name, source_calendar_id, created_at, updated_at";

#[derive(FromRow)]
struct NonWorkingDayRow {
    id: Uuid,
    date: jiff_sqlx::Date,
    name: String,
    source_calendar_id: Option<Uuid>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<NonWorkingDayRow> for NonWorkingDayDto {
    fn from(row: NonWorkingDayRow) -> Self {
        Self {
            id: row.id,
            date: row.date.to_jiff(),
            name: row.name,
            source_calendar_id: row.source_calendar_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

pub(in crate::modules::work_patterns) async fn list_holidays(
    pool: &PgPool,
    from: Option<Date>,
    to: Option<Date>,
) -> Result<Vec<NonWorkingDayDto>, AppError> {
    let sql = format!(
        "SELECT {HOLIDAY_COLUMNS} FROM non_working_days \
         WHERE deleted_at IS NULL \
           AND ($1::date IS NULL OR date >= $1) \
           AND ($2::date IS NULL OR date <= $2) \
         ORDER BY date ASC, id ASC"
    );
    let rows: Vec<NonWorkingDayRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind((from).map(jiff_sqlx::Date::from))
        .bind((to).map(jiff_sqlx::Date::from))
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(NonWorkingDayDto::from).collect())
}

pub(in crate::modules::work_patterns) async fn bulk_insert_holidays(
    pool: &PgPool,
    items: &[ValidatedHolidayInput],
) -> Result<i32, AppError> {
    if items.is_empty() {
        return Ok(0);
    }
    let dates: Vec<jiff_sqlx::Date> = items
        .iter()
        .map(|item| jiff_sqlx::Date::from(item.date))
        .collect();
    let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    let calendar_ids: Vec<Option<Uuid>> =
        items.iter().map(|item| item.source_calendar_id).collect();
    let mut tx = pool.begin().await?;
    let res = sqlx::query(
        "INSERT INTO non_working_days (date, name, source_calendar_id) \
         SELECT * FROM UNNEST($1::date[], $2::text[], $3::uuid[]) \
         ON CONFLICT (date) WHERE deleted_at IS NULL DO NOTHING",
    )
    .bind(&dates)
    .bind(&names)
    .bind(&calendar_ids)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    i32::try_from(res.rows_affected()).map_err(|_| AppError::internal("Holiday import overflow"))
}

pub(in crate::modules::work_patterns) async fn update_holiday(
    pool: &PgPool,
    id: Uuid,
    name: &str,
) -> Result<NonWorkingDayDto, AppError> {
    let sql = format!(
        "UPDATE non_working_days SET name = $2, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {HOLIDAY_COLUMNS}"
    );
    let row: Option<NonWorkingDayRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(name)
        .fetch_optional(pool)
        .await?;
    row.map(NonWorkingDayDto::from)
        .ok_or_else(|| AppError::not_found("Hari libur tidak ditemukan"))
}

pub(in crate::modules::work_patterns) async fn soft_delete_holiday(
    pool: &PgPool,
    id: Uuid,
) -> Result<NonWorkingDayDto, AppError> {
    let sql = format!(
        "UPDATE non_working_days SET deleted_at = now(), updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {HOLIDAY_COLUMNS}"
    );
    let row: Option<NonWorkingDayRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(NonWorkingDayDto::from)
        .ok_or_else(|| AppError::not_found("Hari libur tidak ditemukan"))
}

pub(in crate::modules::work_patterns) async fn is_non_working_day(
    pool: &PgPool,
    date: Date,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM non_working_days WHERE date = $1 AND deleted_at IS NULL)",
    )
    .bind(jiff_sqlx::Date::from(date))
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(in crate::modules::work_patterns) async fn list_holiday_dates_in_range(
    pool: &PgPool,
    start: Date,
    end: Date,
) -> Result<HashSet<Date>, AppError> {
    let dates: Vec<jiff_sqlx::Date> = sqlx::query_scalar(
        "SELECT date FROM non_working_days \
         WHERE deleted_at IS NULL AND date >= $1 AND date <= $2",
    )
    .bind(jiff_sqlx::Date::from(start))
    .bind(jiff_sqlx::Date::from(end))
    .fetch_all(pool)
    .await?;
    Ok(dates.into_iter().map(jiff_sqlx::Date::to_jiff).collect())
}
