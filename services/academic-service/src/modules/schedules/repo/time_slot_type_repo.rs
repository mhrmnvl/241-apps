use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::{
    TimeSlotTypeDto, ValidatedCreateTimeSlotType, ValidatedUpdateTimeSlotType,
};
use crate::shared::day::Day;

#[derive(FromRow)]
struct TimeSlotTypeRow {
    id: Uuid,
    code: String,
    name: String,
    is_lesson: bool,
    days: Vec<String>,
    default_duration_minutes: i32,
}

impl TimeSlotTypeRow {
    fn into_dto(self) -> Result<TimeSlotTypeDto, AppError> {
        let days = self
            .days
            .iter()
            .map(|raw| Day::from_db(raw))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(TimeSlotTypeDto {
            id: self.id,
            code: self.code,
            name: self.name,
            is_lesson: self.is_lesson,
            days,
            default_duration_minutes: self.default_duration_minutes,
        })
    }
}

pub(crate) async fn list_all(pool: &PgPool) -> Result<Vec<TimeSlotTypeDto>, AppError> {
    let rows: Vec<TimeSlotTypeRow> = sqlx::query_as(
        "SELECT id, code, name, is_lesson, days::text[] AS days, default_duration_minutes
         FROM time_slot_types
         WHERE deleted_at IS NULL
         ORDER BY code ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TimeSlotTypeRow::into_dto).collect()
}

pub(crate) async fn exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM time_slot_types WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(found)
}

pub(crate) async fn code_exists(
    pool: &PgPool,
    code: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM time_slot_types
            WHERE code = $1 AND deleted_at IS NULL
              AND ($2::uuid IS NULL OR id <> $2)
        )",
    )
    .bind(code)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(found)
}

pub(crate) async fn create(
    pool: &PgPool,
    input: &ValidatedCreateTimeSlotType,
) -> Result<TimeSlotTypeDto, AppError> {
    let days: Vec<&str> = input.days.iter().map(|d| d.as_str()).collect();
    let row: TimeSlotTypeRow = sqlx::query_as(
        "INSERT INTO time_slot_types (code, name, is_lesson, days, default_duration_minutes)
         VALUES ($1, $2, $3, $4::varchar(16)[], $5)
         RETURNING id, code, name, is_lesson, days::text[] AS days, default_duration_minutes",
    )
    .bind(&input.code)
    .bind(&input.name)
    .bind(input.is_lesson)
    .bind(&days)
    .bind(input.default_duration_minutes)
    .fetch_one(pool)
    .await?;
    row.into_dto()
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateTimeSlotType,
) -> Result<Option<TimeSlotTypeDto>, AppError> {
    let days: Option<Vec<&str>> = input
        .days
        .as_ref()
        .map(|list| list.iter().map(|d| d.as_str()).collect());
    let row: Option<TimeSlotTypeRow> = sqlx::query_as(
        "UPDATE time_slot_types
         SET code = COALESCE($2, code),
             name = COALESCE($3, name),
             is_lesson = COALESCE($4, is_lesson),
             days = COALESCE($5::varchar(16)[], days),
             default_duration_minutes = COALESCE($6, default_duration_minutes)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, code, name, is_lesson, days::text[] AS days, default_duration_minutes",
    )
    .bind(id)
    .bind(input.code.as_deref())
    .bind(input.name.as_deref())
    .bind(input.is_lesson)
    .bind(days)
    .bind(input.default_duration_minutes)
    .fetch_optional(pool)
    .await?;
    row.map(TimeSlotTypeRow::into_dto).transpose()
}

pub(crate) async fn has_active_time_slots(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM time_slots WHERE type_id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(used)
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE time_slot_types SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}
