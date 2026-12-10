use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::access_attempt::{
    AttemptState, LOCK_MINUTES, MAX_FAILURES,
};

pub async fn get_attempt(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<AttemptState, ExamError> {
    let row: Option<(i32, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT failures, locked_until FROM exam_access_attempts
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    Ok(
        row.map_or_else(AttemptState::default, |(failures, locked_until)| {
            AttemptState {
                failures,
                locked_until,
            }
        }),
    )
}

pub async fn register_failure(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    let mut tx = pool.begin().await?;
    let failures: i32 = sqlx::query_scalar(
        "INSERT INTO exam_access_attempts (schedule_id, student_id, failures, updated_at)
         VALUES ($1, $2, 1, NOW())
         ON CONFLICT (schedule_id, student_id) DO UPDATE
         SET failures = exam_access_attempts.failures + 1, updated_at = NOW()
         RETURNING failures",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_one(&mut *tx)
    .await?;
    if failures >= MAX_FAILURES {
        let locked_until = now + TimeDelta::minutes(LOCK_MINUTES);
        sqlx::query(
            "UPDATE exam_access_attempts
             SET failures = 0, locked_until = $3, updated_at = NOW()
             WHERE schedule_id = $1 AND student_id = $2 AND failures >= $4",
        )
        .bind(schedule_id)
        .bind(student_id)
        .bind(locked_until)
        .bind(MAX_FAILURES)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn clear_attempts(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<(), ExamError> {
    sqlx::query("DELETE FROM exam_access_attempts WHERE schedule_id = $1 AND student_id = $2")
        .bind(schedule_id)
        .bind(student_id)
        .execute(pool)
        .await?;
    Ok(())
}
