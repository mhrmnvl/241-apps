use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::{CalendarTypeDto, CreateCalendarTypeInput, UpdateCalendarTypeInput};

#[derive(FromRow)]
struct CalendarTypeRow {
    id: Uuid,
    name: String,
    is_holiday: bool,
    is_active: bool,
}

impl From<CalendarTypeRow> for CalendarTypeDto {
    fn from(row: CalendarTypeRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            is_holiday: row.is_holiday,
            is_active: row.is_active,
        }
    }
}

pub(super) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<CalendarTypeDto, AppError> {
    let row: Option<CalendarTypeRow> = sqlx::query_as(
        "SELECT id, name, is_holiday, is_active
         FROM academic_calendar_types
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("CALENDAR_TYPE_NOT_FOUND"))?;
    Ok(CalendarTypeDto::from(row))
}

pub(super) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<(Vec<CalendarTypeDto>, i64), AppError> {
    let pattern = contains_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM academic_calendar_types
         WHERE deleted_at IS NULL
           AND ($1::bool IS NULL OR is_active = $1)
           AND ($2::text IS NULL OR name ILIKE $2)",
    )
    .bind(is_active)
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let rows: Vec<CalendarTypeRow> = sqlx::query_as(
        "SELECT id, name, is_holiday, is_active
         FROM academic_calendar_types
         WHERE deleted_at IS NULL
           AND ($1::bool IS NULL OR is_active = $1)
           AND ($2::text IS NULL OR name ILIKE $2)
         ORDER BY name ASC, id ASC
         LIMIT $3 OFFSET $4",
    )
    .bind(is_active)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;

    Ok((rows.into_iter().map(CalendarTypeDto::from).collect(), total))
}

pub(super) async fn insert(
    pool: &PgPool,
    input: &CreateCalendarTypeInput,
) -> Result<CalendarTypeDto, AppError> {
    let row: CalendarTypeRow = sqlx::query_as(
        "INSERT INTO academic_calendar_types (name, is_holiday, is_active)
         VALUES ($1, $2, $3)
         RETURNING id, name, is_holiday, is_active",
    )
    .bind(&input.name)
    .bind(input.is_holiday.unwrap_or(false))
    .bind(input.is_active.unwrap_or(true))
    .fetch_one(pool)
    .await?;
    Ok(CalendarTypeDto::from(row))
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateCalendarTypeInput,
) -> Result<CalendarTypeDto, AppError> {
    let row: Option<CalendarTypeRow> = sqlx::query_as(
        "UPDATE academic_calendar_types
         SET name = COALESCE($2, name),
             is_holiday = COALESCE($3, is_holiday),
             is_active = COALESCE($4, is_active)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, is_holiday, is_active",
    )
    .bind(id)
    .bind(&input.name)
    .bind(input.is_holiday)
    .bind(input.is_active)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("CALENDAR_TYPE_NOT_FOUND"))?;
    Ok(CalendarTypeDto::from(row))
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE academic_calendar_types
         SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("CALENDAR_TYPE_NOT_FOUND"));
    }
    Ok(())
}
