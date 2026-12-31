use jiff::civil::Date;
use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use sqlx::{Executor, FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{CALENDAR_DETAIL_SELECT, CalendarDetailRow, hydrate_classrooms};
use crate::modules::calendars::dto::{
    AcademicCalendarDto, CalendarListFilter, CalendarState, SchoolHolidayDto,
};

#[derive(FromRow)]
struct CalendarStateRow {
    academic_year_id: Uuid,
    semester_id: Option<Uuid>,
    type_id: Uuid,
    start_date: jiff_sqlx::Date,
    end_date: jiff_sqlx::Date,
    start_time: Option<jiff_sqlx::Time>,
    end_time: Option<jiff_sqlx::Time>,
}

impl From<CalendarStateRow> for CalendarState {
    fn from(row: CalendarStateRow) -> Self {
        Self {
            academic_year_id: row.academic_year_id,
            semester_id: row.semester_id,
            type_id: row.type_id,
            start_date: row.start_date.to_jiff(),
            end_date: row.end_date.to_jiff(),
            start_time: row.start_time.map(jiff_sqlx::Time::to_jiff),
            end_time: row.end_time.map(jiff_sqlx::Time::to_jiff),
        }
    }
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<AcademicCalendarDto, AppError> {
    let sql = format!("{CALENDAR_DETAIL_SELECT} WHERE ac.id = $1 AND ac.deleted_at IS NULL");
    let row: Option<CalendarDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("CALENDAR_ENTRY_NOT_FOUND"))?;
    let mut items = vec![AcademicCalendarDto::from(row)];
    hydrate_classrooms(pool, &mut items).await?;
    items
        .pop()
        .ok_or_else(|| AppError::not_found("CALENDAR_ENTRY_NOT_FOUND"))
}

pub(crate) async fn lock_state_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<CalendarState, AppError> {
    let row: Option<CalendarStateRow> = sqlx::query_as(
        "SELECT academic_year_id, semester_id, type_id, start_date, end_date, start_time, end_time
         FROM academic_calendars
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("CALENDAR_ENTRY_NOT_FOUND"))?;
    Ok(CalendarState::from(row))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &CalendarListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<AcademicCalendarDto>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM academic_calendars ac
         WHERE ac.deleted_at IS NULL
           AND ($1::uuid IS NULL OR ac.academic_year_id = $1)
           AND ($2::uuid IS NULL OR ac.semester_id = $2)
           AND ($3::uuid IS NULL OR ac.type_id = $3)
           AND ($4::boolean IS NULL OR ac.is_public = $4)",
    )
    .bind(filter.academic_year)
    .bind(filter.semester)
    .bind(filter.calendar_type)
    .bind(filter.is_public)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{CALENDAR_DETAIL_SELECT}
         WHERE ac.deleted_at IS NULL
           AND ($1::uuid IS NULL OR ac.academic_year_id = $1)
           AND ($2::uuid IS NULL OR ac.semester_id = $2)
           AND ($3::uuid IS NULL OR ac.type_id = $3)
           AND ($4::boolean IS NULL OR ac.is_public = $4)
         ORDER BY ac.start_date ASC, ac.id ASC
         LIMIT $5 OFFSET $6"
    );
    let rows: Vec<CalendarDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.academic_year)
        .bind(filter.semester)
        .bind(filter.calendar_type)
        .bind(filter.is_public)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    let mut items: Vec<AcademicCalendarDto> =
        rows.into_iter().map(AcademicCalendarDto::from).collect();
    hydrate_classrooms(pool, &mut items).await?;
    Ok((items, total))
}

pub(crate) async fn list_school_holidays(
    pool: &PgPool,
    from: Date,
    to: Date,
) -> Result<Vec<SchoolHolidayDto>, AppError> {
    let rows: Vec<(Uuid, String, jiff_sqlx::Date, jiff_sqlx::Date)> = sqlx::query_as(
        "SELECT ac.id, ac.title, ac.start_date, ac.end_date
         FROM academic_calendars ac
         JOIN academic_calendar_types act ON act.id = ac.type_id
         WHERE ac.deleted_at IS NULL AND act.is_holiday AND ac.start_time IS NULL
           AND ac.start_date <= $2 AND ac.end_date >= $1
           AND NOT EXISTS (
             SELECT 1 FROM academic_calendar_classrooms acc
             WHERE acc.academic_calendar_id = ac.id
           )
         ORDER BY ac.start_date ASC, ac.id ASC",
    )
    .bind(jiff_sqlx::Date::from(from))
    .bind(jiff_sqlx::Date::from(to))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, title, start_date, end_date)| SchoolHolidayDto {
            id,
            title,
            start_date: start_date.to_jiff(),
            end_date: end_date.to_jiff(),
        })
        .collect())
}

pub(crate) async fn academic_year_exists<'e, E>(exec: E, id: Uuid) -> Result<bool, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM academic_years WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(exec)
    .await?;
    Ok(exists)
}

pub(crate) async fn calendar_type_exists<'e, E>(exec: E, id: Uuid) -> Result<bool, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM academic_calendar_types WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(exec)
    .await?;
    Ok(exists)
}

pub(crate) async fn find_semester_academic_year_id<'e, E>(
    exec: E,
    id: Uuid,
) -> Result<Option<Uuid>, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let year_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT academic_year_id FROM semesters WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(exec)
    .await?;
    Ok(year_id)
}

pub(crate) async fn count_existing_classrooms<'e, E>(exec: E, ids: &[Uuid]) -> Result<i64, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM classrooms WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_one(exec)
    .await?;
    Ok(count)
}
