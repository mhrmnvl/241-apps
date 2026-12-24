use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::ValidatedHolidayInput;
use super::super::http::dto::{HolidayDto, NonWorkingDayDto};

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

pub(in crate::modules::work_patterns) async fn list_staff_holidays(
    pool: &PgPool,
    from: Date,
    to: Date,
) -> Result<Vec<HolidayDto>, AppError> {
    let rows: Vec<(Uuid, jiff_sqlx::Date, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT id, date, name, source_calendar_id FROM non_working_days \
         WHERE deleted_at IS NULL AND date BETWEEN $1 AND $2",
    )
    .bind(jiff_sqlx::Date::from(from))
    .bind(jiff_sqlx::Date::from(to))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, date, name, source_calendar_id)| HolidayDto {
            id: Some(id),
            date: date.to_jiff(),
            name,
            source_calendar_id,
        })
        .collect())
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
    let mut tx = pool.begin().await?;
    let res = sqlx::query(
        "INSERT INTO non_working_days (date, name) \
         SELECT * FROM UNNEST($1::date[], $2::text[]) \
         ON CONFLICT (date) WHERE deleted_at IS NULL DO NOTHING",
    )
    .bind(&dates)
    .bind(&names)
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
        .ok_or_else(|| AppError::not_found("HOLIDAY_NOT_FOUND"))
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
        .ok_or_else(|| AppError::not_found("HOLIDAY_NOT_FOUND"))
}
