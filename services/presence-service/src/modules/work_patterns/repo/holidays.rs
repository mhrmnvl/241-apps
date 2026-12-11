use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::ValidatedHolidayInput;
use super::super::http::dto::NonWorkingDayDto;

const HOLIDAY_COLUMNS: &str = "id, date, name, source_calendar_id, created_at, updated_at";

#[derive(FromRow)]
struct NonWorkingDayRow {
    id: Uuid,
    date: NaiveDate,
    name: String,
    source_calendar_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<NonWorkingDayRow> for NonWorkingDayDto {
    fn from(row: NonWorkingDayRow) -> Self {
        Self {
            id: row.id,
            date: row.date,
            name: row.name,
            source_calendar_id: row.source_calendar_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub(in crate::modules::work_patterns) async fn list_holidays(
    pool: &PgPool,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
) -> Result<Vec<NonWorkingDayDto>, AppError> {
    let sql = format!(
        "SELECT {HOLIDAY_COLUMNS} FROM non_working_days \
         WHERE deleted_at IS NULL \
           AND ($1::date IS NULL OR date >= $1) \
           AND ($2::date IS NULL OR date <= $2) \
         ORDER BY date ASC, id ASC"
    );
    let rows: Vec<NonWorkingDayRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(from)
        .bind(to)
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
    let dates: Vec<NaiveDate> = items.iter().map(|item| item.date).collect();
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
    date: NaiveDate,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM non_working_days WHERE date = $1 AND deleted_at IS NULL)",
    )
    .bind(date)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(in crate::modules::work_patterns) async fn list_holiday_dates_in_range(
    pool: &PgPool,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<HashSet<NaiveDate>, AppError> {
    let dates: Vec<NaiveDate> = sqlx::query_scalar(
        "SELECT date FROM non_working_days \
         WHERE deleted_at IS NULL AND date >= $1 AND date <= $2",
    )
    .bind(start)
    .bind(end)
    .fetch_all(pool)
    .await?;
    Ok(dates.into_iter().collect())
}
