use jiff::{SignedDuration, Timestamp};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::access_attempt::{
    AttemptState, LOCK_MINUTES, MAX_FAILURES, is_locked,
};

async fn increment_or_lock_tx(
    conn: &mut PgConnection,
    schedule_id: Uuid,
    student_id: Uuid,
    now: Timestamp,
) -> Result<(), ExamError> {
    let failures: i32 = sqlx::query_scalar(
        "INSERT INTO exam_access_attempts (schedule_id, student_id, failures, updated_at)
         VALUES ($1, $2, 1, NOW())
         ON CONFLICT (schedule_id, student_id) DO UPDATE
         SET failures = exam_access_attempts.failures + 1, updated_at = NOW()
         RETURNING failures",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_one(&mut *conn)
    .await?;
    if failures >= MAX_FAILURES {
        let locked_until = now + SignedDuration::from_mins(LOCK_MINUTES);
        sqlx::query(
            "UPDATE exam_access_attempts
             SET failures = 0, locked_until = $3, updated_at = NOW()
             WHERE schedule_id = $1 AND student_id = $2 AND failures >= $4",
        )
        .bind(schedule_id)
        .bind(student_id)
        .bind(jiff_sqlx::Timestamp::from(locked_until))
        .bind(MAX_FAILURES)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

pub async fn verify_and_record_attempt<F>(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
    now: Timestamp,
    verify: F,
) -> Result<(), ExamError>
where
    F: FnOnce() -> bool,
{
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('exam:attempt:' || $1 || ':' || $2))")
        .bind(schedule_id.to_string())
        .bind(student_id.to_string())
        .execute(&mut *tx)
        .await?;
    let row: Option<(i32, Option<jiff_sqlx::Timestamp>)> = sqlx::query_as(
        "SELECT failures, locked_until FROM exam_access_attempts
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_optional(&mut *tx)
    .await?;
    let attempt = row.map_or_else(AttemptState::default, |(failures, locked_until)| {
        AttemptState {
            failures,
            locked_until: locked_until.map(jiff_sqlx::Timestamp::to_jiff),
        }
    });
    if is_locked(attempt, now) {
        tx.commit().await?;
        return Err(ExamError::too_many_requests(
            "Terlalu banyak percobaan. Coba lagi beberapa menit lagi",
        ));
    }
    if verify() {
        if attempt.failures > 0 || attempt.locked_until.is_some() {
            sqlx::query(
                "DELETE FROM exam_access_attempts WHERE schedule_id = $1 AND student_id = $2",
            )
            .bind(schedule_id)
            .bind(student_id)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        return Ok(());
    }
    increment_or_lock_tx(&mut tx, schedule_id, student_id, now).await?;
    tx.commit().await?;
    Err(ExamError::forbidden("Token ujian salah"))
}
