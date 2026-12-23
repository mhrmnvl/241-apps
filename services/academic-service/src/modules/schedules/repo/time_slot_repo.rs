use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::{
    TimeSlotDto, TimeSlotTypeDto, ValidatedCreateTimeSlot, ValidatedUpdateTimeSlot,
};
use crate::shared::day::Day;
use crate::shared::time_format::format_hh_mm;

const TIME_SLOT_SELECT: &str = "
    SELECT
        ts.id, ts.type_id, ts.name, ts.start_time, ts.end_time, ts.\"order\" AS slot_order,
        tst.code AS type_code, tst.name AS type_name, tst.is_lesson AS type_is_lesson,
        tst.days::text[] AS type_days,
        tst.default_duration_minutes AS type_default_duration_minutes
    FROM time_slots ts
    JOIN time_slot_types tst ON tst.id = ts.type_id
";

#[derive(FromRow)]
pub(crate) struct TimeSlotRow {
    pub id: Uuid,
    pub type_id: Uuid,
    pub name: String,
    pub start_time: jiff_sqlx::Time,
    pub end_time: jiff_sqlx::Time,
    pub slot_order: i32,
    pub type_code: String,
    pub type_name: String,
    pub type_is_lesson: bool,
    pub type_days: Vec<String>,
    pub type_default_duration_minutes: i32,
}

impl TimeSlotRow {
    pub(crate) fn into_dto(self) -> Result<TimeSlotDto, AppError> {
        let days = self
            .type_days
            .iter()
            .map(|raw| Day::from_db(raw))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(TimeSlotDto {
            id: self.id,
            type_id: self.type_id,
            name: self.name,
            start_time: format_hh_mm(self.start_time.to_jiff()),
            end_time: format_hh_mm(self.end_time.to_jiff()),
            order: self.slot_order,
            slot_type: TimeSlotTypeDto {
                id: self.type_id,
                code: self.type_code,
                name: self.type_name,
                is_lesson: self.type_is_lesson,
                days,
                default_duration_minutes: self.type_default_duration_minutes,
            },
        })
    }
}

pub(crate) async fn list_all(pool: &PgPool) -> Result<Vec<TimeSlotDto>, AppError> {
    let sql = format!(
        "{TIME_SLOT_SELECT}
         WHERE ts.deleted_at IS NULL AND tst.deleted_at IS NULL
         ORDER BY ts.\"order\" ASC, ts.start_time ASC, ts.id ASC"
    );
    let rows: Vec<TimeSlotRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TimeSlotRow::into_dto).collect()
}

pub(crate) async fn find_row_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<TimeSlotRow>, AppError> {
    let sql = format!(
        "{TIME_SLOT_SELECT}
         WHERE ts.id = $1 AND ts.deleted_at IS NULL AND tst.deleted_at IS NULL"
    );
    let row: Option<TimeSlotRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub(crate) async fn order_exists(
    pool: &PgPool,
    type_id: Uuid,
    order: i32,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM time_slots
            WHERE type_id = $1 AND \"order\" = $2 AND deleted_at IS NULL
              AND ($3::uuid IS NULL OR id <> $3)
        )",
    )
    .bind(type_id)
    .bind(order)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(found)
}

pub(crate) async fn create(
    pool: &PgPool,
    input: &ValidatedCreateTimeSlot,
) -> Result<TimeSlotDto, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO time_slots (name, start_time, end_time, \"order\", type_id)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(&input.name)
    .bind(input.start_time.to_sqlx())
    .bind(input.end_time.to_sqlx())
    .bind(input.order)
    .bind(input.type_id)
    .fetch_one(pool)
    .await?;
    find_row_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("TIME_SLOT_NOT_FOUND"))?
        .into_dto()
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateTimeSlot,
) -> Result<TimeSlotDto, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE time_slots
         SET name = COALESCE($2, name),
             start_time = COALESCE($3, start_time),
             end_time = COALESCE($4, end_time),
             \"order\" = COALESCE($5, \"order\"),
             type_id = COALESCE($6, type_id)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(input.name.as_deref())
    .bind(input.start_time.map(ToSqlx::to_sqlx))
    .bind(input.end_time.map(ToSqlx::to_sqlx))
    .bind(input.order)
    .bind(input.type_id)
    .fetch_optional(pool)
    .await?;
    let updated_id = updated.ok_or_else(|| AppError::not_found("TIME_SLOT_NOT_FOUND"))?;
    find_row_by_id(pool, updated_id)
        .await?
        .ok_or_else(|| AppError::not_found("TIME_SLOT_NOT_FOUND"))?
        .into_dto()
}

pub(crate) async fn exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM time_slots WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(found)
}

pub(crate) async fn has_active_schedules(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM schedules WHERE time_slot_id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(used)
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE time_slots SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}
