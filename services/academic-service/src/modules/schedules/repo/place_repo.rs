use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub(crate) async fn place_schedule_tx(
    tx: &mut Transaction<'_, Postgres>,
    assignment_id: Uuid,
    time_slot_id: Uuid,
    day: &str,
    room: Option<&str>,
) -> Result<bool, AppError> {
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM schedules
         WHERE teaching_assignment_id = $1 AND day = $2 AND time_slot_id = $3
           AND deleted_at IS NULL)",
    )
    .bind(assignment_id)
    .bind(day)
    .bind(time_slot_id)
    .fetch_one(&mut **tx)
    .await?;
    if taken {
        return Ok(false);
    }
    let restored = sqlx::query(
        "UPDATE schedules SET deleted_at = NULL, room = COALESCE($4, room)
         WHERE id = (SELECT id FROM schedules
             WHERE teaching_assignment_id = $1 AND day = $2 AND time_slot_id = $3
             ORDER BY deleted_at DESC, id ASC LIMIT 1)
           AND deleted_at IS NOT NULL",
    )
    .bind(assignment_id)
    .bind(day)
    .bind(time_slot_id)
    .bind(room)
    .execute(&mut **tx)
    .await?;
    if restored.rows_affected() > 0 {
        return Ok(true);
    }
    let created = sqlx::query(
        "INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (teaching_assignment_id, day, time_slot_id)
            WHERE deleted_at IS NULL DO NOTHING",
    )
    .bind(assignment_id)
    .bind(time_slot_id)
    .bind(day)
    .bind(room)
    .execute(&mut **tx)
    .await?;
    Ok(created.rows_affected() > 0)
}
