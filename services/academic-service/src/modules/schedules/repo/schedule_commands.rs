use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{ScheduleRow, schedule_queries};
use crate::modules::schedules::domain::schedule_inputs::{
    ValidatedCreateSchedule, ValidatedUpdateSchedule,
};
use crate::shared::day::Day;

pub(crate) async fn restore_or_insert(
    pool: &PgPool,
    input: &ValidatedCreateSchedule,
) -> Result<ScheduleRow, AppError> {
    let soft_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM schedules
         WHERE teaching_assignment_id = $1 AND day = $2 AND time_slot_id = $3
           AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1",
    )
    .bind(input.teaching_assignment_id)
    .bind(input.day.as_str())
    .bind(input.time_slot_id)
    .fetch_optional(pool)
    .await?;

    let id = if let Some(existing_id) = soft_id {
        sqlx::query_scalar(
            "UPDATE schedules SET deleted_at = NULL, room = $2 WHERE id = $1 RETURNING id",
        )
        .bind(existing_id)
        .bind(input.room.as_deref())
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_scalar(
            "INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(input.teaching_assignment_id)
        .bind(input.time_slot_id)
        .bind(input.day.as_str())
        .bind(input.room.as_deref())
        .fetch_one(pool)
        .await?
    };
    schedule_queries::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Jadwal tidak ditemukan"))
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateSchedule,
) -> Result<ScheduleRow, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE schedules
         SET teaching_assignment_id = COALESCE($2, teaching_assignment_id),
             time_slot_id = COALESCE($3, time_slot_id),
             day = COALESCE($4, day),
             room = CASE WHEN $5 THEN $6 ELSE room END
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(input.teaching_assignment_id)
    .bind(input.time_slot_id)
    .bind(input.day.map(Day::as_str))
    .bind(input.room.is_changed())
    .bind(input.room.value().map(String::as_str))
    .fetch_optional(pool)
    .await?;
    let updated_id = updated.ok_or_else(|| AppError::not_found("Jadwal tidak ditemukan"))?;
    schedule_queries::find_by_id(pool, updated_id)
        .await?
        .ok_or_else(|| AppError::not_found("Jadwal tidak ditemukan"))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE schedules SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if deleted.is_none() {
        return Err(AppError::not_found("Jadwal tidak ditemukan"));
    }
    Ok(())
}
